// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-function-inl.h, src/objects/js-function.cc, src/objects/js-function.h

use crate::instance_types;
use crate::builtin::__va_list_tag;
use crate::builtin_definitions::builtin;
use crate::imports::stdout;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just, just_move, nothing_6, nothing_bool};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_106;
use crate::lib::memory::UniquePtrI8Array;
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseDisableTemporaryObjectTracking, OptionalMoveBaseFnFunction_20, optional, optional_2,
};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag, JSDispatchHandleAliasTag};
use crate::src::base::flags::{FlagsFooEnum, FlagsPropertyHandlerFlags, bitand_2, bitand_4};
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_le_2, check_le_3, cmp_eq_impl_13, cmp_le_impl_i32, fatal, unreachable, v8_fatal,
};
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::{StrongAlias, eq_2};
use crate::src::baseline::baseline::can_compile_with_baseline;
use crate::src::baseline::baseline_batch_compiler::BaselineBatchCompiler;
use crate::src::builtins::builtins::{Builtins, tiering_builtin};
use crate::src::codegen::compiler::{ClearExceptionFlag, Compiler};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationType, CachedTieringDecision, ConcurrencyMode,
    EMBEDDED_FEEDBACK_OPERAND_INDEX, EMBEDDER_DATA_SLOT_SIZE_IN_TAGGED_SLOTS, HeapObjectReferenceType,
    NO_SOURCE_POSITION, NULL_JS_DISPATCH_HANDLE, RELAXED_STORE, RELEASE_STORE, RelaxedLoadTag, ReleaseStoreTag,
    ShouldThrow, TAGGED_SIZE_LOG2, UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX, UNINITIALIZED_EMBEDDED_FEEDBACK,
    WhereToStart, is_concurrent,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::base::bits::count_leading_zeros_u32;
use crate::src::copies::lib::optional::eq_v_code_kind;
use crate::src::debug::debug::{Debug, DisableTemporaryObjectTracking};
use crate::src::execution::isolate::{Isolate, assign_return_on_exception_2, assign_return_on_exception_3, stack_check};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::tiering_manager::TieringManager;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleNullJSPrototype, Handle, direct_handle_tagged, handle, indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::ic::ic::IC;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::Bytecodes;
use crate::src::logging::log::V8FileLogger;
use crate::src::numbers::conversions::double_to_integer;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, cast_ptr, trusted_cast, try_cast, try_cast_object_direct_handle};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::code_kind::{
    CodeKind, CodeKindFlag, JS_FUNCTION_CODE_KINDS_MASK, OPTIMIZED_JS_FUNCTION_CODE_KINDS_MASK, code_kind_flag,
    code_kind_is_js_function, code_kind_is_optimized_js_function, code_kind_to_code_kind_flag, code_kind_to_string,
};
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::{ElementsKind, get_corresponding_rab_gsab_elements_kind};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata, FeedbackSlotKind, FeedbackVector};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::{
    is_async_function, is_async_generator_function, is_class_constructor, is_derived_constructor,
    is_generator_function, is_resumable_function,
};
use crate::src::objects::heap_object::{
    HeapObject, is_accessor_info_heap_object, is_class_positions, is_closure_feedback_cell_array,
    is_context_heap_object, is_feedback_vector_heap_object, is_js_bound_function_heap_object,
    is_js_function_heap_object, is_js_receiver, is_js_receiver_heap_object, is_js_wrapped_function_heap_object,
    is_string, is_tuple2,
};
use crate::src::objects::instance_type::{InstanceType, is_js_function, is_js_function_without_prototype_map};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::{AccessorInfoHandling, JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState};
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{is_js_object_that_can_be_tracked_as_prototype_heap_object, is_number};
use crate::src::objects::objects::{EnforceDefineSemantics, Object, TransitionKindFlag, WriteBarrierMode, short_print};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::oddball_predicates::{is_null, is_the_hole_tagged, is_undefined_object};
use crate::src::objects::property_details::{ABSENT, DONT_ENUM, READ_ONLY};
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::struct_::{ClassPositions, Tuple2};
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedJSPrototype, TaggedObject, TaggedSmiUnionCode, TaggedStringUnion, TaggedUnion,
};
use crate::src::objects::tagged_field::{JSDispatchHandleMember, TaggedMember};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{
    Union, UnionFeedbackVectorUndefined, UnionHeapNumberBigInt, UnionHeapNumberSourceTextModule,
    UnionJSFunctionJSBoundFunction, UnionMapTheHole,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot, print_f, print_f_io_file};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionOrBoundFunctionOrWrappedFunction {
    pub base: JSObject,
}

impl JSFunctionOrBoundFunctionOrWrappedFunction {
    pub const LENGTH_DESCRIPTOR_INDEX: i32 = 0;

    pub const NAME_DESCRIPTOR_INDEX: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBoundFunction {
    pub base: JSFunctionOrBoundFunctionOrWrappedFunction,
    pub bound_target_function: TaggedMember<UnionJSFunctionJSBoundFunction>,
    pub bound_this: TaggedMember<UnionHeapNumberSourceTextModule>,
    pub bound_arguments: TaggedMember<FixedArray>,
}

impl JSBoundFunction {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWrappedFunction {
    pub base: JSFunctionOrBoundFunctionOrWrappedFunction,
    pub wrapped_target_function: TaggedMember<UnionJSFunctionJSBoundFunction>,
    pub context: TaggedMember<NativeContext>,
}

impl JSWrappedFunction {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BudgetModification {
    Reduce,
    Raise,
    Reset,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunction {
    pub base: JSFunctionOrBoundFunctionOrWrappedFunction,
    pub dispatch_handle: JSDispatchHandleMember,
    pub shared_function_info: TaggedMember<SharedFunctionInfo>,
    pub context: TaggedMember<Context>,
    pub feedback_cell: TaggedMember<FeedbackCell>,
}

impl JSFunction {
    /// Fast binding requires length and name accessors.
    pub const MIN_DESCRIPTORS_FOR_FAST_BIND_AND_WRAP: i32 = 2;

    pub const NAME_DESCRIPTOR_INDEX: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionWithoutPrototype {
    pub base: JSFunction,
}

impl JSFunctionWithoutPrototype {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    pub const MIN_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionWithPrototype {
    pub base: JSFunction,
    pub prototype_or_initial_map: TaggedMember<UnionMapTheHole>,
}

impl JSFunctionWithPrototype {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    pub const MIN_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSClassConstructor {
    pub base: JSFunctionWithPrototype,
}

impl JSBoundFunction {
    // Include the non-inl header before the rest of the headers.

    // Include other inline headers *after* including js-function.h, such that e.g.
    // the definition of JSFunction is available (and this comment prevents
    // clang-format from merging that include into the following ones).

    // Has to be the last include (doesn't have include guards):

    /// JSBoundFunction accessors.
    #[inline]
    pub unsafe fn bound_target_function(this: *const Self) -> TaggedUnion<UnionJSFunctionJSBoundFunction> {
        (*this).bound_target_function.load_2()
    }

    #[inline]
    pub unsafe fn set_bound_target_function(
        this: *mut Self,
        value: TaggedUnion<UnionJSFunctionJSBoundFunction>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<UnionJSFunctionJSBoundFunction>>::store_heap_object_ptr(
            &raw mut (*this).bound_target_function,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_this(this: *const Self) -> TaggedUnion<UnionHeapNumberSourceTextModule, TaggedObject> {
        (*this).bound_this.load_3()
    }

    #[inline]
    pub unsafe fn set_bound_this(
        this: *mut Self,
        value: TaggedUnion<UnionHeapNumberSourceTextModule, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<UnionHeapNumberSourceTextModule>>::store_heap_object_ptr_2(
            &raw mut (*this).bound_this,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_arguments(this: *const Self) -> Tagged<FixedArray> {
        cast::<Tagged<FixedArray>, Tagged<FixedArray>, FixedArray, FixedArray>((*this).bound_arguments.load())
    }

    #[inline]
    pub unsafe fn set_bound_arguments(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedMember<FixedArray>>::store(
            &raw mut (*this).bound_arguments,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }
}

impl JSWrappedFunction {
    /// JSWrappedFunction accessors.
    #[inline]
    pub unsafe fn wrapped_target_function(this: *const Self) -> TaggedUnion<UnionJSFunctionJSBoundFunction> {
        (*this).wrapped_target_function.load_2()
    }

    #[inline]
    pub unsafe fn set_wrapped_target_function(
        this: *mut Self,
        value: TaggedUnion<UnionJSFunctionJSBoundFunction>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<UnionJSFunctionJSBoundFunction>>::store_heap_object_ptr(
            &raw mut (*this).wrapped_target_function,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_context(this: *mut Self, value: Tagged<NativeContext>, mode: WriteBarrierMode) {
        <TaggedMember<NativeContext>>::store(
            &raw mut (*this).context,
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
    pub unsafe fn raw_feedback_cell(this: *const Self) -> Tagged<FeedbackCell> {
        cast::<Tagged<FeedbackCell>, Tagged<FeedbackCell>, FeedbackCell, FeedbackCell>((*this).feedback_cell.load())
    }

    /// [raw_feedback_cell]: Gives raw access to the FeedbackCell used to hold the
    /// FeedbackVector eventually. Generally this shouldn't be used to get the
    /// feedback_vector, instead use feedback_vector() which correctly deals with
    /// the JSFunction's bytecode being flushed.
    #[inline]
    pub unsafe fn set_raw_feedback_cell(this: *mut Self, value: Tagged<FeedbackCell>, mode: WriteBarrierMode) {
        <TaggedMember<FeedbackCell>>::store(
            &raw mut (*this).feedback_cell,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    /// [raw_feedback_cell] (synchronized version) When this is initialized from a
    /// newly allocated object (instead of a root sentinel), it should
    /// be written with release store semantics.
    #[inline]
    pub unsafe fn raw_feedback_cell_with_acquire_load_tag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> Tagged<FeedbackCell> {
        cast::<Tagged<FeedbackCell>, Tagged<FeedbackCell>, FeedbackCell, FeedbackCell>(
            <TaggedMember<FeedbackCell>>::acquire_load::<Tagged<FeedbackCell>>(&raw const (*this).feedback_cell),
        )
    }

    /// [raw_feedback_cell] (synchronized version) When this is initialized from a
    /// newly allocated object (instead of a root sentinel), it should
    /// be written with release store semantics.
    #[inline]
    pub unsafe fn set_raw_feedback_cell_release_store_tag(
        this: *mut Self,
        value: Tagged<FeedbackCell>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<FeedbackCell>>::release_store::<Tagged<FeedbackCell>>(
            &raw mut (*this).feedback_cell,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    /// Functions related to feedback vector. feedback_vector() can be used once
    /// the function has feedback vectors allocated. feedback vectors may not be
    /// available after compile when lazily allocating feedback vectors.
    #[inline]
    pub unsafe fn feedback_vector(this: *const Self) -> Tagged<FeedbackVector> {
        cast::<
            TaggedUnion<UnionFeedbackVectorUndefined>,
            Tagged<FeedbackVector>,
            FeedbackVector,
            UnionFeedbackVectorUndefined,
        >(FeedbackCell::value(Self::raw_feedback_cell(this).arrow()))
    }

    #[inline]
    pub unsafe fn closure_feedback_cell_array(this: *const Self) -> Tagged<ClosureFeedbackCellArray> {
        cast::<
            TaggedUnion<UnionFeedbackVectorUndefined>,
            Tagged<ClosureFeedbackCellArray>,
            ClosureFeedbackCellArray,
            UnionFeedbackVectorUndefined,
        >(FeedbackCell::value(Self::raw_feedback_cell(this).arrow()))
    }

    /// Completes inobject slack tracking on initial map if it is active.
    #[inline]
    pub unsafe fn complete_inobject_slack_tracking_if_active(this: *mut Self, isolate: *mut Isolate) {
        if !Self::has_prototype_slot(this) {
            return;
        }
        let mut initial_map = <Tagged<Map>>::new();
        if Self::try_get_initial_map(this, &raw mut initial_map)
            && Map::is_inobject_slack_tracking_in_progress(initial_map.arrow())
        {
            MapUpdater::complete_inobject_slack_tracking(isolate, initial_map);
        }
    }

    /// Get the abstract code associated with the function, which will either be
    /// an InstructionStream object or a BytecodeArray.
    #[inline]
    pub unsafe fn abstract_code(this: *mut Self, isolate: *mut Isolate) -> Tagged<AbstractCode> {
        if Self::active_tier_is_ignition(this, IsolateForSandbox::new::<Isolate>(isolate)) {
            cast::<Tagged<BytecodeArray>, Tagged<AbstractCode>, AbstractCode, BytecodeArray>(
                SharedFunctionInfo::get_bytecode_array_isolate(Self::shared(this).arrow(), isolate),
            )
        } else {
            cast::<Tagged<Code>, Tagged<AbstractCode>, AbstractCode, Code>(Self::code_with_tag(
                this,
                IsolateForSandbox::new::<Isolate>(isolate),
                ACQUIRE_LOAD,
            ))
        }
    }

    #[inline]
    pub unsafe fn length(this: *mut Self) -> u32 { SharedFunctionInfo::length(Self::shared(this).arrow()) as u32 }

    #[inline]
    pub unsafe fn update_optimized_code(
        this: *mut Self,
        isolate: *mut Isolate,
        code: Tagged<Code>,
        mode: WriteBarrierMode,
    ) {
        if Code::is_context_specialized(code.arrow()) {
            // We can only set context-specialized code for single-closure cells.
            if HeapObject::map(Self::raw_feedback_cell(this).arrow() as *const HeapObject)
                .base
                .base
                .ne(ReadOnlyRoots::from_isolate(isolate).one_closure_cell_map().base.base.base)
            {
                return;
            }
        }
        Self::update_code_impl(this, isolate, code, mode, false);
    }

    #[inline]
    pub unsafe fn update_code_impl(
        this: *mut Self,
        isolate: *mut Isolate,
        value: Tagged<Code>,
        mode: WriteBarrierMode,
        keep_tiering_request: bool,
    ) {
        let mut handle = Self::dispatch_handle(this);
        if eq_2::<JSDispatchHandleAliasTag>(handle, NULL_JS_DISPATCH_HANDLE) {
            handle = FeedbackCell::dispatch_handle(Self::raw_feedback_cell(this).arrow());
            Self::set_dispatch_handle(this, handle, mode);
        }
        if Code::is_optimized_code(value.arrow()) {
            // Required for being able to deoptimize this code.
            Code::set_js_dispatch_handle(value.arrow(), handle);
        }
        if keep_tiering_request {
            JSDispatchTable::set_code_keep_tiering_request(
                Isolate::js_dispatch_table(isolate),
                handle,
                value,
                TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base.base),
                isolate,
                mode,
            );
        } else {
            JSDispatchTable::set_code(
                Isolate::js_dispatch_table(isolate),
                handle,
                value,
                TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base.base),
                isolate,
                mode,
            );
        }
        if (*V8_FLAGS.p()).log_function_events.to_bool() {
            JSDispatchTable::set_tiering_request(
                Isolate::js_dispatch_table(isolate),
                handle,
                tiering_builtin::FUNCTION_LOG_NEXT_EXECUTION,
                isolate,
            );
        }
    }

    #[inline]
    pub unsafe fn update_code(this: *mut Self, isolate: *mut Isolate, code: Tagged<Code>, mode: WriteBarrierMode) {
        // Optimized code must go through UpdateOptimized code, which sets a
        // back-reference in the code object to the dispatch handle for
        // deoptimization.
        check!(!Code::is_optimized_code(code.arrow()), c"!code->is_optimized_code()");
        Self::update_code_impl(this, isolate, code, mode, false);
    }

    #[inline]
    pub unsafe fn update_code_keep_tiering_requests(
        this: *mut Self,
        isolate: *mut Isolate,
        code: Tagged<Code>,
        mode: WriteBarrierMode,
    ) {
        check!(!Code::is_optimized_code(code.arrow()), c"!code->is_optimized_code()");
        Self::update_code_impl(this, isolate, code, mode, true);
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
    pub unsafe fn code(this: *const Self, isolate: IsolateForSandbox) -> Tagged<Code> {
        JSDispatchTable::get_code(Isolate::js_dispatch_table(Isolate::Current()), Self::dispatch_handle(this))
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
    pub unsafe fn code_with_tag(this: *const Self, isolate: IsolateForSandbox, tag: AcquireLoadTag) -> Tagged<Code> {
        JSDispatchTable::get_code(
            Isolate::js_dispatch_table(Isolate::Current()),
            Self::dispatch_handle_with_acquire_load_tag(this, tag),
        )
    }

    /// Returns the raw content of the Code field. When reading from a background
    /// thread, the code field may still be uninitialized, in which case the field
    /// contains Smi::zero().
    #[inline]
    pub unsafe fn raw_code(this: *const Self, isolate: IsolateForSandbox) -> TaggedSmiUnionCode {
        let handle = Self::dispatch_handle(this);
        if eq_2::<JSDispatchHandleAliasTag>(handle, NULL_JS_DISPATCH_HANDLE) {
            return TaggedSmiUnionCode::from_tagged_smi(Smi::zero());
        }
        TaggedSmiUnionCode::from_tagged::<Code>(JSDispatchTable::get_code(
            Isolate::js_dispatch_table(Isolate::Current()),
            handle,
        ))
    }

    #[inline]
    pub unsafe fn raw_code_with_tag(
        this: *const Self,
        isolate: IsolateForSandbox,
        tag: AcquireLoadTag,
    ) -> TaggedSmiUnionCode {
        let handle = Self::dispatch_handle_with_acquire_load_tag(this, tag);
        if eq_2::<JSDispatchHandleAliasTag>(handle, NULL_JS_DISPATCH_HANDLE) {
            return TaggedSmiUnionCode::from_tagged_smi(Smi::zero());
        }
        TaggedSmiUnionCode::from_tagged::<Code>(JSDispatchTable::get_code(
            Isolate::js_dispatch_table(Isolate::Current()),
            handle,
        ))
    }

    #[inline]
    pub unsafe fn allocate_dispatch_handle(
        function: DirectHandle<Self>,
        isolate: *mut Isolate,
        parameter_count: u16,
        code: DirectHandle<Code>,
        mode: WriteBarrierMode,
    ) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        HeapObject::allocate_and_install_js_dispatch_handle::<Self>(
            function,
            offset_of!(Self, dispatch_handle),
            isolate,
            parameter_count,
            code,
            mode,
        )
    }

    #[inline]
    pub unsafe fn clear_dispatch_handle(this: *mut Self) {
        JSDispatchHandleMember::relaxed_clear(&raw mut (*this).dispatch_handle);
    }

    #[inline]
    pub unsafe fn set_dispatch_handle(
        this: *mut Self,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        mode: WriteBarrierMode,
    ) {
        JSDispatchHandleMember::release_store(
            &raw mut (*this).dispatch_handle,
            &raw mut (*this).base.base.base.base,
            handle,
            mode,
        );
    }

    #[inline]
    pub unsafe fn dispatch_handle(this: *const Self) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        JSDispatchHandleMember::relaxed_load(&raw const (*this).dispatch_handle)
    }

    #[inline]
    pub unsafe fn dispatch_handle_with_acquire_load_tag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        JSDispatchHandleMember::acquire_load(&raw const (*this).dispatch_handle)
    }

    #[inline]
    pub unsafe fn context_with_acquire_load_tag(this: *const Self, p1: AcquireLoadTag) -> Tagged<Context> {
        cast::<Tagged<Context>, Tagged<Context>, Context, Context>(<TaggedMember<Context>>::acquire_load::<
            Tagged<Context>,
        >(&raw const (*this).context))
    }

    #[inline]
    pub unsafe fn set_context_release_store_tag(
        this: *mut Self,
        value: Tagged<Context>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Context>>::release_store::<Tagged<Context>>(
            &raw mut (*this).context,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_context(this: *mut Self, value: Tagged<Context>, mode: WriteBarrierMode) {
        <TaggedMember<Context>>::store(&raw mut (*this).context, &raw mut (*this).base.base.base.base, value, mode);
    }

    /// [shared]: The information about the function that can be shared by
    /// instances.
    /// TODO(ishell): Why relaxed read but release store?
    #[inline]
    pub unsafe fn shared(this: *const Self) -> Tagged<SharedFunctionInfo> {
        cast::<Tagged<SharedFunctionInfo>, Tagged<SharedFunctionInfo>, SharedFunctionInfo, SharedFunctionInfo>(
            <TaggedMember<SharedFunctionInfo>>::relaxed_load::<Tagged<SharedFunctionInfo>>(
                &raw const (*this).shared_function_info,
            ),
        )
    }

    #[inline]
    pub unsafe fn shared_with_relaxed_load_tag(this: *const Self, p1: RelaxedLoadTag) -> Tagged<SharedFunctionInfo> {
        cast::<Tagged<SharedFunctionInfo>, Tagged<SharedFunctionInfo>, SharedFunctionInfo, SharedFunctionInfo>(
            <TaggedMember<SharedFunctionInfo>>::relaxed_load::<Tagged<SharedFunctionInfo>>(
                &raw const (*this).shared_function_info,
            ),
        )
    }

    /// [shared]: The information about the function that can be shared by
    /// instances.
    #[inline]
    pub unsafe fn set_shared(this: *mut Self, value: Tagged<SharedFunctionInfo>, mode: WriteBarrierMode) {
        // Release semantics to support acquire read in needs_reset_due_to_flushed_bytecode
        <TaggedMember<SharedFunctionInfo>>::release_store::<Tagged<SharedFunctionInfo>>(
            &raw mut (*this).shared_function_info,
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
        FeedbackVector::tiering_in_progress(Self::feedback_vector(this).arrow())
    }

    /// NB: Tiering includes Optimization and Logging requests.
    #[inline]
    pub unsafe fn is_tiering_requested_or_in_progress(this: *const Self, isolate: *mut Isolate) -> bool {
        if !Self::has_feedback_vector(this) {
            return false;
        }
        Self::tiering_in_progress(this)
            || JSDispatchTable::is_tiering_requested(Isolate::js_dispatch_table(isolate), Self::dispatch_handle(this))
    }

    #[inline]
    pub unsafe fn is_maglev_requested(this: *const Self, isolate: *mut Isolate) -> bool {
        let jdt = Isolate::js_dispatch_table(isolate);
        let entrypoint = JSDispatchTable::get_entrypoint(jdt, Self::dispatch_handle(this));
        let embedded_data = EmbeddedData::from_blob_with_isolate(isolate);
        if entrypoint == EmbeddedData::instruction_start_of(&raw const embedded_data, builtin::StartMaglevOptimizeJob) {
            return tiering_builtin::START_MAGLEV_OPTIMIZE_JOB != tiering_builtin::FUNCTION_LOG_NEXT_EXECUTION;
        }
        if entrypoint == EmbeddedData::instruction_start_of(&raw const embedded_data, builtin::OptimizeMaglevEager) {
            return tiering_builtin::OPTIMIZE_MAGLEV_EAGER != tiering_builtin::FUNCTION_LOG_NEXT_EXECUTION;
        }
        false
    }

    #[inline]
    pub unsafe fn is_turbofan_requested(this: *const Self, isolate: *mut Isolate) -> bool {
        let jdt = Isolate::js_dispatch_table(isolate);
        let entrypoint = JSDispatchTable::get_entrypoint(jdt, Self::dispatch_handle(this));
        let embedded_data = EmbeddedData::from_blob_with_isolate(isolate);
        if entrypoint == EmbeddedData::instruction_start_of(&raw const embedded_data, builtin::StartTurbofanOptimizeJob)
        {
            return tiering_builtin::START_TURBOFAN_OPTIMIZE_JOB != tiering_builtin::FUNCTION_LOG_NEXT_EXECUTION;
        }
        if entrypoint == EmbeddedData::instruction_start_of(&raw const embedded_data, builtin::OptimizeTurbofanEager) {
            return tiering_builtin::OPTIMIZE_TURBOFAN_EAGER != tiering_builtin::FUNCTION_LOG_NEXT_EXECUTION;
        }
        false
    }

    #[inline]
    pub unsafe fn is_optimization_requested(this: *const Self, isolate: *mut Isolate) -> bool {
        Self::is_maglev_requested(this, isolate) || Self::is_turbofan_requested(this, isolate)
    }

    #[inline(always)]
    pub unsafe fn get_requested_optimization_if_any(
        this: *const Self,
        isolate: *mut Isolate,
        mode: ConcurrencyMode,
    ) -> optional<CodeKind> {
        let jdt = Isolate::js_dispatch_table(isolate);
        let mut entrypoint = JSDispatchTable::get_entrypoint(jdt, Self::dispatch_handle(this));
        let embedded_data = EmbeddedData::from_blob_with_isolate(isolate);
        let mut builtin = GetRequestedOptimizationIfAnyClosure::call(&GetRequestedOptimizationIfAnyClosure {
            entrypoint: &raw mut entrypoint,
            embedded_data: &raw const embedded_data,
        });
        if !builtin.to_bool() {
            return optional::<CodeKind>::new_code_kind();
        }
        match *optional::<i32>::deref_mut(&raw mut builtin) {
            tiering_builtin::OPTIMIZE_MAGLEV_EAGER => {
                if matches!(mode, ConcurrencyMode::Synchronous) {
                    return optional::from_v(CodeKind::MAGLEV);
                }
            }
            tiering_builtin::START_MAGLEV_OPTIMIZE_JOB => {
                if matches!(mode, ConcurrencyMode::Concurrent) {
                    return optional::from_v(CodeKind::MAGLEV);
                }
            }
            tiering_builtin::OPTIMIZE_TURBOFAN_EAGER => {
                if matches!(mode, ConcurrencyMode::Synchronous) {
                    return optional::from_v(CodeKind::TURBOFAN_JS);
                }
            }
            tiering_builtin::START_TURBOFAN_OPTIMIZE_JOB => {
                if matches!(mode, ConcurrencyMode::Concurrent) {
                    return optional::from_v(CodeKind::TURBOFAN_JS);
                }
            }
            tiering_builtin::MARK_LAZY_DEOPTIMIZED
            | tiering_builtin::MARK_REOPTIMIZE_LAZY_DEOPTIMIZED
            | tiering_builtin::MARK_FLUSHED
            | tiering_builtin::FUNCTION_LOG_NEXT_EXECUTION => {}
            _ => {}
        }
        optional::<CodeKind>::new_code_kind()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetRequestedOptimizationIfAnyClosure {
    pub entrypoint: *mut usize,
    pub embedded_data: *const EmbeddedData,
}

impl GetRequestedOptimizationIfAnyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> optional<i32> {
        if *(*this).entrypoint
            == EmbeddedData::instruction_start_of((*this).embedded_data, builtin::StartMaglevOptimizeJob)
        {
            return optional::from_v(tiering_builtin::START_MAGLEV_OPTIMIZE_JOB);
        }
        if *(*this).entrypoint
            == EmbeddedData::instruction_start_of((*this).embedded_data, builtin::OptimizeMaglevEager)
        {
            return optional::from_v(tiering_builtin::OPTIMIZE_MAGLEV_EAGER);
        }
        if *(*this).entrypoint
            == EmbeddedData::instruction_start_of((*this).embedded_data, builtin::StartTurbofanOptimizeJob)
        {
            return optional::from_v(tiering_builtin::START_TURBOFAN_OPTIMIZE_JOB);
        }
        if *(*this).entrypoint
            == EmbeddedData::instruction_start_of((*this).embedded_data, builtin::OptimizeTurbofanEager)
        {
            return optional::from_v(tiering_builtin::OPTIMIZE_TURBOFAN_EAGER);
        }
        if *(*this).entrypoint
            == EmbeddedData::instruction_start_of((*this).embedded_data, builtin::FunctionLogNextExecution)
        {
            return optional::from_v(tiering_builtin::FUNCTION_LOG_NEXT_EXECUTION);
        }
        if *(*this).entrypoint
            == EmbeddedData::instruction_start_of((*this).embedded_data, builtin::MarkReoptimizeLazyDeoptimized)
        {
            return optional::from_v(tiering_builtin::MARK_REOPTIMIZE_LAZY_DEOPTIMIZED);
        }
        if *(*this).entrypoint
            == EmbeddedData::instruction_start_of((*this).embedded_data, builtin::MarkLazyDeoptimized)
        {
            return optional::from_v(tiering_builtin::MARK_LAZY_DEOPTIMIZED);
        }
        if *(*this).entrypoint == EmbeddedData::instruction_start_of((*this).embedded_data, builtin::MarkFlushed) {
            return optional::from_v(tiering_builtin::MARK_FLUSHED);
        }
        optional::<i32>::new_2()
    }
}

impl JSFunction {
    #[inline]
    pub unsafe fn reset_tiering_requests(this: *mut Self, isolate: *mut Isolate) {
        if Self::has_feedback_vector(this) {
            FeedbackVector::reset_osr_urgency(Self::feedback_vector(this).arrow());
        }
        JSDispatchTable::reset_tiering_request(Isolate::js_dispatch_table(isolate), Self::dispatch_handle(this));
    }

    #[inline]
    pub unsafe fn set_tiering_in_progress(
        this: *mut Self,
        isolate: *mut Isolate,
        in_progress: bool,
        osr_offset: BytecodeOffset,
    ) {
        if !Self::has_feedback_vector(this) {
            return;
        }
        if osr_offset.is_none() {
            FeedbackVector::set_tiering_in_progress(Self::feedback_vector(this).arrow(), in_progress);
            Self::set_interrupt_budget(this, isolate, BudgetModification::Reset, optional::<CodeKind>::new_code_kind());
        } else {
            FeedbackVector::set_osr_tiering_in_progress(Self::feedback_vector(this).arrow(), in_progress);
        }
    }

    #[inline]
    pub unsafe fn osr_tiering_in_progress(this: *mut Self) -> bool {
        FeedbackVector::osr_tiering_in_progress(Self::feedback_vector(this).arrow())
    }

    #[inline]
    pub unsafe fn has_feedback_vector(this: *const Self) -> bool {
        SharedFunctionInfo::is_compiled(Self::shared(this).arrow())
            && is_feedback_vector_heap_object(FeedbackCell::value(Self::raw_feedback_cell(this).arrow()).base)
    }

    /// Functions related to closure feedback cell array that holds feedback cells
    /// used to create closures from this function. We allocate closure feedback
    /// cell arrays after compile, when we want to allocate feedback vectors
    /// lazily.
    #[inline]
    pub unsafe fn has_closure_feedback_cell_array(this: *const Self) -> bool {
        SharedFunctionInfo::is_compiled(Self::shared(this).arrow())
            && is_closure_feedback_cell_array(FeedbackCell::value(Self::raw_feedback_cell(this).arrow()).base)
    }

    /// [context]: The context for this function.
    #[inline]
    pub unsafe fn context(this: *mut Self) -> Tagged<Context> {
        cast::<Tagged<Context>, Tagged<Context>, Context, Context>((*this).context.load())
    }

    #[inline]
    pub unsafe fn has_context(this: *const Self) -> bool { is_context_heap_object((*this).context.load().base) }

    #[inline]
    pub unsafe fn global_proxy(this: *mut Self) -> Tagged<JSGlobalProxy> {
        Context::global_proxy(Self::context(this).arrow())
    }

    #[inline]
    pub unsafe fn native_context(this: *mut Self) -> Tagged<NativeContext> {
        Context::native_context(Self::context(this).arrow())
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
    pub unsafe fn prototype_or_initial_map(this: *const Self, p1: AcquireLoadTag) -> TaggedUnion<UnionMapTheHole> {
        cast::<TaggedUnion<UnionMapTheHole>, TaggedUnion<UnionMapTheHole>, UnionMapTheHole, UnionMapTheHole>(
            <TaggedMember<UnionMapTheHole>>::acquire_load::<TaggedUnion<UnionMapTheHole>>(
                &raw const (*this).prototype_or_initial_map,
            ),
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
        value: TaggedUnion<UnionMapTheHole>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<UnionMapTheHole>>::release_store::<TaggedUnion<UnionMapTheHole>>(
            &raw mut (*this).prototype_or_initial_map,
            &raw mut (*this).base.base.base.base.base,
            value,
            mode,
        );
    }
}

impl JSFunction {
    #[inline]
    pub unsafe fn prototype_or_initial_map(this: *const Self, tag: AcquireLoadTag) -> TaggedUnion<UnionMapTheHole> {
        JSFunctionWithPrototype::prototype_or_initial_map(
            cast_ptr::<Self, JSFunctionWithPrototype, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow(),
            tag,
        )
    }

    #[inline]
    pub unsafe fn set_prototype_or_initial_map(
        this: *mut Self,
        value: TaggedUnion<UnionMapTheHole>,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        JSFunctionWithPrototype::set_prototype_or_initial_map(
            cast_ptr::<Self, JSFunctionWithPrototype, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow(),
            value,
            tag,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_prototype_slot(this: *const Self) -> bool {
        // It's slightly cheaper to check for JSFunctionWithoutPrototype because
        // there's only one such instance type.
        !is_js_function_without_prototype_map(HeapObject::map(&raw const (*this).base.base.base.base))
    }
}

/// This struct is defined outside of JSFunction class because the V8_OBJECT
/// macro enables "-Wpadded" warning (requirement for explicit padding) which
/// we don't need for this struct.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeOrInitialMapData {
    pub instance_prototype: TaggedJSPrototype,
    pub non_instance_prototype_tuple: Tagged<Tuple2>,
    pub non_instance_prototype: TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
    pub initial_map: Tagged<Map>,
    pub has_instance_prototype: bool,
    pub has_non_instance_prototype: bool,
    pub has_initial_map: bool,
}

impl PrototypeOrInitialMapData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            instance_prototype: TaggedJSPrototype::new(),
            non_instance_prototype_tuple: <Tagged<Tuple2>>::new(),
            non_instance_prototype: TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::new(),
            initial_map: <Tagged<Map>>::new(),
            has_instance_prototype: false,
            has_non_instance_prototype: false,
            has_initial_map: false,
        }
    }
}

impl JSFunction {
    #[inline]
    pub unsafe fn try_get_prototype_or_initial_map(this: *const Self, out: *mut PrototypeOrInitialMapData) -> bool {
        let mut proto_or_map = Self::prototype_or_initial_map(this, ACQUIRE_LOAD).base;
        if is_the_hole_tagged(proto_or_map) {
            return false;
        }
        (*out).has_instance_prototype = false;
        (*out).has_non_instance_prototype = false;
        (*out).has_initial_map = false;
        let mut tuple = <Tagged<Tuple2>>::new();
        if try_cast::<TaggedHeapObject, Tagged<Tuple2>, Tuple2, HeapObject, (), (), (), (), (), (), false>(
            proto_or_map,
            &raw mut tuple,
        ) {
            (*out).non_instance_prototype_tuple = tuple;
            (*out).has_non_instance_prototype = true;
            (*out).non_instance_prototype =
                cast::<TaggedObject, TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt, Object>(
                    Tuple2::value2(tuple.arrow()),
                );
            proto_or_map = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(Tuple2::value1(tuple.arrow()));
        }
        let mut initial_map = <Tagged<Map>>::new();
        if try_cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject, (), (), (), (), (), (), false>(
            proto_or_map,
            &raw mut initial_map,
        ) {
            (*out).instance_prototype = Map::prototype(initial_map.arrow());
            (*out).has_initial_map = true;
            (*out).initial_map = initial_map;
            (*out).has_instance_prototype = !is_null((*out).instance_prototype.base);
            return true;
        }
        (*out).has_instance_prototype = true;
        TaggedJSPrototype::assign::<Tagged<JSReceiver>, JSReceiver>(
            &raw mut (*out).instance_prototype,
            cast::<TaggedHeapObject, Tagged<JSReceiver>, JSReceiver, HeapObject>(proto_or_map),
        );
        true
    }

    #[inline]
    pub unsafe fn try_get_initial_map(this: *const Self, out_initial_map: *mut Tagged<Map>) -> bool {
        let mut pomd = PrototypeOrInitialMapData::new();
        if !Self::try_get_prototype_or_initial_map(this, &raw mut pomd) {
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
    pub unsafe fn initial_map(this: *const Self) -> Tagged<Map> {
        let mut initial_map = <Tagged<Map>>::new();
        Self::try_get_initial_map(this, &raw mut initial_map);
        initial_map
    }

    #[inline]
    pub unsafe fn has_initial_map(this: *const Self) -> bool {
        let mut initial_map = <Tagged<Map>>::new();
        Self::try_get_initial_map(this, &raw mut initial_map)
    }

    /// Returns true if the function has an initialized instance prototype value
    /// (the prototype that will be set as __proto__ for instances created by this
    /// function).
    #[inline]
    pub unsafe fn has_instance_prototype(this: *const Self) -> bool {
        let mut pomd = PrototypeOrInitialMapData::new();
        if !Self::try_get_prototype_or_initial_map(this, &raw mut pomd) {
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
        let mut pomd = PrototypeOrInitialMapData::new();
        Self::try_get_prototype_or_initial_map(this, &raw mut pomd)
    }

    /// Returns true if this function's kind guarantees that it has a
    /// non-configurable "prototype" property.
    #[inline]
    pub unsafe fn has_prototype_property(this: *const Self) -> bool {
        (Self::has_prototype_slot(this)
            && Map::is_constructor(HeapObject::map(&raw const (*this).base.base.base.base).arrow()))
            || is_generator_function(SharedFunctionInfo::kind(Self::shared(this).arrow()))
    }

    /// Returns true if accessing function's "prototype" property requires a
    /// property lookup (i.e. the function kind does not guarantee that it has
    /// a non-configurable "prototype" property).
    #[inline]
    pub unsafe fn prototype_requires_runtime_lookup(this: *const Self) -> bool {
        if !Self::has_prototype_property(this) {
            return true;
        }
        let proto_or_map = TaggedObject::from_tagged_impl(Self::prototype_or_initial_map(this, ACQUIRE_LOAD).base.base);
        is_tuple2(proto_or_map)
    }

    /// Returns instance prototype object based on function's kind which should
    /// be used when function is in non-instance prototype mode.
    /// See https://tc39.es/ecma262/#sec-ordinarycreatefromconstructor and
    /// https://tc39.es/ecma262/#sec-getprototypefromconstructor.
    #[inline]
    pub unsafe fn get_intrinsic_default_proto(this: *const Self) -> Tagged<JSReceiver> {
        let kind = SharedFunctionInfo::kind(Self::shared(this).arrow());
        let native_context = Context::native_context(Self::context_with_acquire_load_tag(this, ACQUIRE_LOAD).arrow());
        <Tagged<JSReceiver>>::from_tagged::<JSObject>(if is_generator_function(kind) {
            if is_async_function(kind) {
                Context::initial_async_generator_prototype(native_context.arrow() as *const Context)
            } else {
                Context::initial_generator_prototype(native_context.arrow() as *const Context)
            }
        } else {
            Context::initial_object_prototype(native_context.arrow() as *const Context)
        })
    }

    #[inline]
    pub unsafe fn instance_prototype(this: *const Self) -> Tagged<JSReceiver> {
        let mut pomd = PrototypeOrInitialMapData::new();
        Self::try_get_prototype_or_initial_map(this, &raw mut pomd);
        // By the time of this query, the instance prototype must already be fully
        // set (initial map's prototype might be temporarily set to Null during
        // bootstrapping and creation of builtins prototypes).
        cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(pomd.instance_prototype)
    }

    #[inline]
    pub unsafe fn prototype(this: *const Self) -> TaggedUnion<UnionHeapNumberBigInt, TaggedObject> {
        let mut pomd = PrototypeOrInitialMapData::new();
        Self::try_get_prototype_or_initial_map(this, &raw mut pomd);
        if pomd.has_non_instance_prototype {
            return pomd.non_instance_prototype;
        }
        TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged_union::<Union<JSReceiver, Null>>(
            pomd.instance_prototype,
        )
    }

    /// Returns if this function has been compiled to native code yet.
    #[inline]
    pub unsafe fn is_compiled(this: *const Self, isolate: IsolateForSandbox) -> bool {
        !eq_2::<JSDispatchHandleAliasTag>(
            Self::dispatch_handle_with_acquire_load_tag(this, ACQUIRE_LOAD),
            NULL_JS_DISPATCH_HANDLE,
        ) && Code::builtin_id(Self::code_with_tag(this, isolate, ACQUIRE_LOAD).arrow()) != builtin::CompileLazy
            && SharedFunctionInfo::is_compiled(Self::shared(this).arrow())
    }

    /// Resets function to clear compiled data after bytecode has been flushed.
    #[inline]
    pub unsafe fn needs_reset_due_to_flushed_bytecode(this: *mut Self, isolate: *mut Isolate) -> bool {
        // The function is only used sequentially. Concurrent cases need to take care
        // of loading the fields themselves.
        let sfi = cast::<Tagged<SharedFunctionInfo>, Tagged<SharedFunctionInfo>, SharedFunctionInfo, SharedFunctionInfo>(
            Self::shared(this),
        );
        let code = trusted_cast::<TaggedSmiUnionCode, Tagged<Code>, Code, Union<Smi, Code>>(Self::raw_code(
            this,
            IsolateForSandbox::new::<Isolate>(isolate),
        ));
        Self::needs_reset_due_to_flushed_bytecode_with_sfi(this, isolate, sfi, code)
    }

    #[inline]
    pub unsafe fn needs_reset_due_to_flushed_bytecode_with_sfi(
        this: *mut Self,
        isolate: *mut Isolate,
        sfi: Tagged<SharedFunctionInfo>,
        code: Tagged<Code>,
    ) -> bool {
        // With leaptiering we can have compile_lazy as the code object but
        // still an optimization trampoline installed.
        !SharedFunctionInfo::is_compiled(sfi.arrow())
            && (Code::builtin_id(code.arrow()) != builtin::CompileLazy
                || Self::is_optimization_requested(this, isolate))
    }

    /// Returns if the closure's code field has to be updated because it has
    /// stale baseline code.
    #[inline]
    pub unsafe fn needs_reset_due_to_flushed_baseline_code(this: *mut Self, isolate: IsolateForSandbox) -> bool {
        matches!(Code::kind(Self::code(this, isolate).arrow()), CodeKind::BASELINE)
            && !SharedFunctionInfo::has_baseline_code(Self::shared(this).arrow())
    }

    #[inline]
    pub unsafe fn reset_if_code_flushed(
        this: *mut Self,
        isolate: *mut Isolate,
        gc_notify_updated_slot: *mut optional_2<function_106, OptionalMoveBaseFnFunction_20>,
    ) {
        let bytecode_can_flush = (*V8_FLAGS.p()).flush_bytecode.to_bool() || (*V8_FLAGS.p()).stress_snapshot.to_bool();
        let baseline_code_can_flush =
            (*V8_FLAGS.p()).flush_baseline_code.to_bool() || (*V8_FLAGS.p()).stress_snapshot.to_bool();
        if !bytecode_can_flush && !baseline_code_can_flush {
            return;
        }
        if bytecode_can_flush && Self::needs_reset_due_to_flushed_bytecode(this, isolate) {
            // Bytecode was flushed and function is now uncompiled, reset JSFunction
            // by setting code to compile_lazy and clearing the feedback vector.
            Self::reset_tiering_requests(this, isolate);
            Self::update_code(
                this,
                isolate,
                Builtins::code_handle(Isolate::builtins(isolate), builtin::CompileLazy).deref(),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
            {
                rt::temp!(t, optional_2<function_106, OptionalMoveBaseFnFunction_20>);
                FeedbackCell::reset_feedback_vector(Self::raw_feedback_cell(this).arrow(), {
                    optional_2::<function_106, OptionalMoveBaseFnFunction_20>::construct_copy_optional(
                        t.p(),
                        gc_notify_updated_slot,
                    );
                    t.live()
                });
            }
            return;
        }
        if baseline_code_can_flush
            && Self::needs_reset_due_to_flushed_baseline_code(this, IsolateForSandbox::new::<Isolate>(isolate))
        {
            // Flush baseline code from the closure if required
            Self::reset_tiering_requests(this, isolate);
            Self::update_code(
                this,
                isolate,
                Builtins::code_handle(Isolate::builtins(isolate), builtin::InterpreterEntryTrampoline).deref(),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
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
    pub unsafe fn get_attached_code_kinds(this: *const Self, isolate: IsolateForSandbox) -> FlagsPropertyHandlerFlags {
        let kind = Code::kind(Self::code(this, isolate).arrow());
        if !code_kind_is_js_function(kind) {
            return FlagsPropertyHandlerFlags::new_2();
        }
        if code_kind_is_optimized_js_function(kind)
            && Code::marked_for_deoptimization(Self::code(this, isolate).arrow())
        {
            return FlagsPropertyHandlerFlags::new_2();
        }
        FlagsPropertyHandlerFlags::from_flag(code_kind_to_code_kind_flag(kind))
    }

    /// Returns the set of code kinds of compilation artifacts (bytecode,
    /// generated code) attached to this JSFunction.
    /// Note that attached code objects that are marked_for_deoptimization are not
    /// included in this set.
    /// Also considers locations outside of this JSFunction. For example the
    /// optimized code cache slot in the feedback vector, and the shared function
    /// info.
    pub unsafe fn get_available_code_kinds(this: *const Self, isolate: IsolateForSandbox) -> FlagsPropertyHandlerFlags {
        let mut result = Self::get_attached_code_kinds(this, isolate);
        if bitand_4::<CodeKindFlag, i32>(result, code_kind_flag::INTERPRETED_FUNCTION).to_i32() == 0 {
            // The SharedFunctionInfo could have attached bytecode.
            if SharedFunctionInfo::has_bytecode_array(Self::shared(this).arrow()) {
                FlagsPropertyHandlerFlags::bitor_assign(&raw mut result, code_kind_flag::INTERPRETED_FUNCTION);
            }
        }
        if bitand_4::<CodeKindFlag, i32>(result, code_kind_flag::BASELINE).to_i32() == 0 {
            // The SharedFunctionInfo could have attached baseline code.
            if SharedFunctionInfo::has_baseline_code(Self::shared(this).arrow()) {
                FlagsPropertyHandlerFlags::bitor_assign(&raw mut result, code_kind_flag::BASELINE);
            }
        }
        result
    }

    pub unsafe fn trace_optimization_status(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        if !(*V8_FLAGS.p()).trace_opt_status.to_bool() {
            return;
        }
        let isolate = Isolate::Current();
        print_f(c"[optimization status (".as_ptr(), rt::va!());
        {
            let mut arguments = rt::room!([__va_list_tag; 1]);
            rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
            OS::v_print(format, &raw mut arguments as *mut __va_list_tag);
        }
        print_f(c")".as_ptr(), rt::va!());
        if rt::strlen(rt::scoped(Self::debug_name_c_str(this)).0.get()) == 0 {
            print_f(
                c" (anonymous %p)".as_ptr(),
                rt::va!(HeapObject::ptr(&raw const (*this).base.base.base.base) as *mut rt::c_void),
            );
        } else {
            print_f(c" %s".as_ptr(), rt::va!(rt::scoped(Self::debug_name_c_str(this)).0.get()));
        }
        if !Self::has_feedback_vector(this) {
            print_f(c" !feedback]\n".as_ptr(), rt::va!());
            return;
        }
        print_f(
            c" %s".as_ptr(),
            rt::va!(code_kind_to_string(*optional::<CodeKind>::value_mut_3(&mut Self::get_active_tier(
                this,
                IsolateForSandbox::new::<Isolate>(isolate)
            )))),
        );
        if Self::is_maglev_requested(this, isolate) {
            print_f(c" ^M".as_ptr(), rt::va!());
        } else if Self::is_turbofan_requested(this, isolate) {
            print_f(c" ^TF".as_ptr(), rt::va!());
        }
        let feedback = Self::feedback_vector(this);
        let metadata = FeedbackVector::metadata(feedback.arrow());
        let mut i: i32 = 0;
        while i < FeedbackMetadata::slot_count(metadata.arrow()) {
            let slot = FeedbackSlot::with_id(i);
            if matches!(FeedbackMetadata::get_kind(metadata.arrow(), slot), FeedbackSlotKind::JumpLoop) {
                let value = FeedbackVector::get(feedback.arrow(), slot);
                if value.base.is_cleared() {
                    print_f(c" .".as_ptr(), rt::va!());
                } else {
                    let code = CodeWrapper::code(
                        cast::<TaggedHeapObject, Tagged<CodeWrapper>, CodeWrapper, HeapObject>(
                            value.base.get_heap_object_assume_weak(),
                        )
                        .arrow(),
                        IsolateForSandbox::new::<Isolate>(isolate),
                    );
                    print_f(c" %i:".as_ptr(), rt::va!(Code::osr_offset(code.arrow()).to_int()));
                    if matches!(Code::kind(code.arrow()), CodeKind::MAGLEV) {
                        print_f(c"m".as_ptr(), rt::va!());
                    } else {
                        print_f(c"t".as_ptr(), rt::va!());
                    }
                }
            }
            i += 1;
        }
        print_f(c"]\n".as_ptr(), rt::va!());
    }

    pub unsafe fn has_attached_optimized_code(this: *const Self, isolate: IsolateForSandbox) -> bool {
        let result = Self::get_attached_code_kinds(this, isolate);
        bitand_2::<CodeKindFlag>(result, OPTIMIZED_JS_FUNCTION_CODE_KINDS_MASK).to_i32() != 0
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

    pub unsafe fn has_available_higher_tier_code_than(
        this: *const Self,
        isolate: IsolateForSandbox,
        kind: CodeKind,
    ) -> bool {
        Self::has_available_higher_tier_code_than_with_filter(this, isolate, kind, JS_FUNCTION_CODE_KINDS_MASK)
    }

    /// As above but only considers available code kinds passing the filter mask.
    pub unsafe fn has_available_higher_tier_code_than_with_filter(
        this: *const Self,
        isolate: IsolateForSandbox,
        kind: CodeKind,
        filter_mask: FlagsPropertyHandlerFlags,
    ) -> bool {
        let kind_as_int_flag = code_kind_to_code_kind_flag(kind);
        // Smear right - any higher present bit means we have a higher tier available.
        let mask = kind_as_int_flag | kind_as_int_flag.wrapping_sub(1);
        let masked_available_kinds =
            bitand_2::<CodeKindFlag>(Self::get_available_code_kinds(this, isolate), filter_mask);
        bitand_2::<CodeKindFlag>(masked_available_kinds, FlagsPropertyHandlerFlags::with_mask(!mask)).to_i32() != 0
    }

    pub unsafe fn has_available_optimized_code(this: *const Self, isolate: IsolateForSandbox) -> bool {
        let result = Self::get_available_code_kinds(this, isolate);
        bitand_2::<CodeKindFlag>(result, OPTIMIZED_JS_FUNCTION_CODE_KINDS_MASK).to_i32() != 0
    }

    pub unsafe fn has_attached_code_kind(this: *const Self, isolate: IsolateForSandbox, kind: CodeKind) -> bool {
        let result = Self::get_attached_code_kinds(this, isolate);
        bitand_4::<CodeKindFlag, i32>(result, code_kind_to_code_kind_flag(kind)).to_i32() != 0
    }

    pub unsafe fn has_available_code_kind(this: *const Self, isolate: IsolateForSandbox, kind: CodeKind) -> bool {
        let result = Self::get_available_code_kinds(this, isolate);
        bitand_4::<CodeKindFlag, i32>(result, code_kind_to_code_kind_flag(kind)).to_i32() != 0
    }
}

/// Returns false if no highest tier exists (i.e. the function is not compiled),
/// otherwise returns true and sets highest_tier.
pub unsafe fn highest_tier_of(kinds: FlagsPropertyHandlerFlags, highest_tier: *mut CodeKind) -> bool {
    // Higher tiers > lower tiers.
    const { assert!(CodeKind::TURBOFAN_JS as u8 > CodeKind::INTERPRETED_FUNCTION as u8) };
    if kinds.to_i32() == 0 {
        return false;
    }
    let highest_tier_log2 = 31u32.wrapping_sub(count_leading_zeros_u32(kinds.to_i32() as u32)) as i32;
    *highest_tier = CodeKind::code_kind(highest_tier_log2 as u8);
    true
}

impl JSFunction {
    pub unsafe fn get_active_tier(this: *const Self, isolate: IsolateForSandbox) -> optional<CodeKind> {
        let mut highest_tier = CodeKind::BYTECODE_HANDLER;
        if !highest_tier_of(Self::get_available_code_kinds(this, isolate), &raw mut highest_tier) {
            return optional::<CodeKind>::new_code_kind();
        }
        optional::from_v(highest_tier)
    }

    pub unsafe fn active_tier_is_ignition(this: *const Self, isolate: IsolateForSandbox) -> bool {
        eq_v_code_kind(&Self::get_active_tier(this, isolate), &CodeKind::INTERPRETED_FUNCTION)
    }

    pub unsafe fn active_tier_is_baseline(this: *const Self, isolate: IsolateForSandbox) -> bool {
        eq_v_code_kind(&Self::get_active_tier(this, isolate), &CodeKind::BASELINE)
    }

    pub unsafe fn active_tier_is_maglev(this: *const Self, isolate: IsolateForSandbox) -> bool {
        eq_v_code_kind(&Self::get_active_tier(this, isolate), &CodeKind::MAGLEV)
    }

    pub unsafe fn active_tier_is_turbofan(this: *const Self, isolate: IsolateForSandbox) -> bool {
        eq_v_code_kind(&Self::get_active_tier(this, isolate), &CodeKind::TURBOFAN_JS)
    }

    /// Similar to SharedFunctionInfo::can_discard_compiled. Returns true, if the
    /// attached code can be recreated at a later point by replacing it with
    /// compile_lazy.
    pub unsafe fn can_discard_compiled(this: *const Self, isolate: IsolateForSandbox) -> bool {
        // Essentially, what we are asking here is, has this function been compiled
        // from JS code? We can currently tell only indirectly, by looking at
        // available code kinds. If any JS code kind exists, we can discard.
        //
        // Attached optimized code that is marked for deoptimization will not show up
        // in the list of available code kinds, thus we must check for it manually.
        //
        // Note that when the function has not yet been compiled we also return
        // false; that's fine, since nothing must be discarded in that case.
        if code_kind_is_optimized_js_function(Code::kind(Self::code(this, isolate).arrow())) {
            return true;
        }
        let result = Self::get_available_code_kinds(this, isolate);
        bitand_2::<CodeKindFlag>(result, JS_FUNCTION_CODE_KINDS_MASK).to_i32() != 0
    }

    pub unsafe fn get_function_prototype(isolate: *mut Isolate, function: DirectHandle<Self>) -> DirectHandle<Object> {
        if !Self::has_prototype(function.arrow().arrow().arrow()) {
            // Disable temporary object tracking when lazily allocating .prototype for
            // permanent functions. This prevents new permanent objects from being
            // confused with dead temporary objects that left behind stale ranges.
            rt::scoped!(optional_2<DisableTemporaryObjectTracking, OptionalMoveBaseDisableTemporaryObjectTracking>, no_temp_tracking = optional_2::<DisableTemporaryObjectTracking, OptionalMoveBaseDisableTemporaryObjectTracking>::new());
            if !Debug::is_temporary_object(
                Isolate::debug(isolate),
                DirectHandle::<HeapObject>::from_direct_handle_js_function(function),
            ) {
                optional_2::<DisableTemporaryObjectTracking, OptionalMoveBaseDisableTemporaryObjectTracking>::emplace::<
                    Debug,
                >(&raw mut no_temp_tracking, &mut Isolate::debug(isolate));
            }
            let proto = Factory::new_function_prototype(Isolate::factory(isolate), function);
            Self::set_prototype(isolate, function, DirectHandle::<Object>::from_direct_handle_js_object(proto));
        }
        DirectHandle::<Object>::with_object_object(Self::prototype(function.arrow().arrow().arrow()).base, isolate)
    }

    // Tiering up a function happens as follows:
    // 1. RequestOptimization is called
    //    -> From now on `is_optimization_requested` and also
    //    `is_tiering_requested_or_in_progress` return true.
    // 2. On the next function invocation the optimization is triggered. While the
    //    optimization progresses in the background both
    //    `is_tiering_requested_or_in_progress` and `tiering_in_progress` return
    //    true. It also means the optimization is no longer requested (i.e.,
    //    `is_optimization_requested` returns false).
    // 3. Once the compilation job is finalized the functions code is installed
    //    via `update_code` and any remaining flags cleared by
    //    `reset_tiering_requests`.
    // NB: Osr tiering state is tracked separately from these.

    /// Mark this function for optimization. The function will be recompiled
    /// the next time it is executed.
    pub unsafe fn request_optimization(
        this: *mut Self,
        isolate: *mut Isolate,
        target_kind: CodeKind,
        mut mode: ConcurrencyMode,
    ) {
        if !Isolate::concurrent_recompilation_enabled(isolate)
            || Bootstrapper::is_active(Isolate::bootstrapper(isolate))
        {
            mode = ConcurrencyMode::Synchronous;
        }
        if is_concurrent(mode) {
            if Self::tiering_in_progress(this) {
                if (*V8_FLAGS.p()).trace_concurrent_recompilation.to_bool() {
                    print_f(c"  ** Not marking ".as_ptr(), rt::va!());
                    short_print(TaggedObject::from_heap_object(&raw const (*this).base.base.base.base), *stdout.p());
                    print_f(c" -- already in optimization queue.\n".as_ptr(), rt::va!());
                }
                return;
            }
            if (*V8_FLAGS.p()).trace_concurrent_recompilation.to_bool() {
                print_f(c"  ** Marking ".as_ptr(), rt::va!());
                short_print(TaggedObject::from_heap_object(&raw const (*this).base.base.base.base), *stdout.p());
                print_f(c" for concurrent %s recompilation.\n".as_ptr(), rt::va!(code_kind_to_string(target_kind)));
            }
        }
        let jdt = Isolate::js_dispatch_table(isolate);
        match target_kind {
            CodeKind::MAGLEV => match mode {
                ConcurrencyMode::Concurrent => {
                    JSDispatchTable::set_tiering_request(
                        jdt,
                        Self::dispatch_handle(this),
                        tiering_builtin::START_MAGLEV_OPTIMIZE_JOB,
                        isolate,
                    );
                }
                ConcurrencyMode::Synchronous => {
                    JSDispatchTable::set_tiering_request(
                        jdt,
                        Self::dispatch_handle(this),
                        tiering_builtin::OPTIMIZE_MAGLEV_EAGER,
                        isolate,
                    );
                }
            },
            CodeKind::TURBOFAN_JS => match mode {
                ConcurrencyMode::Concurrent => {
                    JSDispatchTable::set_tiering_request(
                        jdt,
                        Self::dispatch_handle(this),
                        tiering_builtin::START_TURBOFAN_OPTIMIZE_JOB,
                        isolate,
                    );
                }
                ConcurrencyMode::Synchronous => {
                    JSDispatchTable::set_tiering_request(
                        jdt,
                        Self::dispatch_handle(this),
                        tiering_builtin::OPTIMIZE_TURBOFAN_EAGER,
                        isolate,
                    );
                }
            },
            _ => {
                unreachable!();
            }
        }
    }

    /// Sets the interrupt budget based on whether the function has a feedback
    /// vector and any optimized code.
    pub unsafe fn set_interrupt_budget(
        this: *mut Self,
        isolate: *mut Isolate,
        kind: BudgetModification,
        override_active_tier: optional<CodeKind>,
    ) {
        let current = FeedbackCell::interrupt_budget(Self::raw_feedback_cell(this).arrow());
        let mut new_budget =
            TieringManager::interrupt_budget_for(isolate, <Tagged<Self>>::from_ptr(this), override_active_tier);
        match kind {
            BudgetModification::Raise => {
                new_budget = current.max(new_budget);
            }
            BudgetModification::Reduce => {
                new_budget = current.min(new_budget);
            }
            BudgetModification::Reset => {}
        }
        FeedbackCell::set_interrupt_budget(Self::raw_feedback_cell(this).arrow(), new_budget);
    }
}

impl JSFunctionOrBoundFunctionOrWrappedFunction {
    /// https://tc39.es/proposal-shadowrealm/#sec-copynameandlength
    pub unsafe fn copy_name_and_length(
        isolate: *mut Isolate,
        function: DirectHandle<Self>,
        target: DirectHandle<JSReceiver>,
        prefix: DirectHandle<String>,
        arg_count: i32,
    ) -> Maybe<bool> {
        // Setup the "length" property based on the "length" of the {target}.
        // If the targets length is the default JSFunction accessor, we can keep the
        // accessor that's installed by default on the
        // JSBoundFunction/JSWrappedFunction. It lazily computes the value from the
        // underlying internal length.
        let function_length_accessor =
            DirectHandle::<AccessorInfo>::from_handle(Factory::function_length_accessor(Isolate::factory(isolate)));
        rt::local!(
            length_lookup = LookupIterator::construct_with_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(target),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(target),
                LookupIteratorConfiguration::OWN
            )
        );
        if !is_js_function_heap_object(target.deref().base)
            || !matches!(LookupIterator::state(length_lookup), LookupIteratorState::ACCESSOR)
            || !LookupIterator::get_accessors(length_lookup)
                .is_identical_to_direct_handle::<AccessorInfo>(function_length_accessor)
        {
            let mut length =
                DirectHandle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::zero().base), isolate);
            let attributes = JSReceiver::get_property_attributes(length_lookup);
            if attributes.is_nothing() {
                return nothing_bool();
            }
            if Maybe::<u32>::from_just(&raw const attributes) != ABSENT {
                let mut target_length = DirectHandle::<Object>::new();
                assign_return_on_exception_2!(&raw mut target_length, Object::get_property(length_lookup, false));
                if is_number(target_length.deref_object()) {
                    length = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        rt::max(
                            0.0f64,
                            double_to_integer(Object::number_value_object(target_length.deref_object()))
                                - arg_count as f64,
                        ),
                    ));
                }
            }
            rt::local!(it = LookupIterator::construct_with_lookup_start_object(isolate, DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_function_or_bound_function_or_wrapped_function(function), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>)), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_function_or_bound_function_or_wrapped_function(function), LookupIteratorConfiguration::DEFAULT));
            if JSObject::define_own_property_ignore_attributes_object_direct_handle(
                it,
                length,
                LookupIterator::property_attributes(it),
                AccessorInfoHandling::DONT_FORCE_FIELD,
                EnforceDefineSemantics::Set,
            )
            .is_empty()
            {
                return nothing_bool();
            }
        }
        // Setup the "name" property based on the "name" of the {target}.
        // If the target's name is the default JSFunction accessor, we can keep the
        // accessor that's installed by default on the
        // JSBoundFunction/JSWrappedFunction. It lazily computes the value from the
        // underlying internal name.
        let function_name_accessor =
            DirectHandle::<AccessorInfo>::from_handle(Factory::function_name_accessor(Isolate::factory(isolate)));
        rt::local!(
            name_lookup = LookupIterator::construct_with_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(target),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::name_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(target),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        if !is_js_function_heap_object(target.deref().base)
            || !matches!(LookupIterator::state(name_lookup), LookupIteratorState::ACCESSOR)
            || !LookupIterator::get_accessors(name_lookup)
                .is_identical_to_direct_handle::<AccessorInfo>(function_name_accessor)
            || (LookupIterator::is_found(name_lookup) && !LookupIterator::holder_is_receiver(name_lookup))
        {
            let mut target_name = DirectHandle::<Object>::new();
            assign_return_on_exception_2!(&raw mut target_name, Object::get_property(name_lookup, false));
            let mut name = DirectHandle::<String>::new();
            if is_string(target_name.deref_object()) {
                assign_return_on_exception_3!(
                    &raw mut name,
                    Name::to_function_name(
                        isolate,
                        DirectHandle::<Name>::from_direct_handle(cast::<
                            DirectHandle<Object>,
                            DirectHandle<String>,
                            String,
                            Object,
                        >(target_name))
                    )
                );
                if !prefix.is_null() {
                    assign_return_on_exception_3!(
                        &raw mut name,
                        FactoryBase::<Factory>::new_cons_string_left_direct_handle(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            prefix,
                            name,
                            AllocationType::Young
                        )
                    );
                }
            } else if prefix.is_null() {
                name = DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ));
            } else {
                name = prefix;
            }
            rt::local!(it = LookupIterator::construct(isolate, DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_function_or_bound_function_or_wrapped_function(function), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::name_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>)), LookupIteratorConfiguration::DEFAULT));
            if JSObject::define_own_property_ignore_attributes_string(
                it,
                name,
                LookupIterator::property_attributes(it),
                AccessorInfoHandling::DONT_FORCE_FIELD,
                EnforceDefineSemantics::Set,
            )
            .is_empty()
            {
                return nothing_bool();
            }
        }
        just_move::<bool>(true)
    }
}

impl JSBoundFunction {
    pub unsafe fn get_name(isolate: *mut Isolate, mut function: DirectHandle<Self>) -> MaybeHandle<String> {
        let prefix =
            Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::bound__string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        let mut target_name = prefix;
        let factory = Isolate::factory(isolate);
        // Concatenate the "bound " up to the last non-bound target.
        while is_js_bound_function_heap_object(Self::bound_target_function(function.arrow().arrow().arrow()).base) {
            if !FactoryBase::<Factory>::new_cons_string_left_handle(
                factory as *mut FactoryBase<Factory>,
                prefix,
                target_name,
                AllocationType::Young,
            )
            .to(&raw mut target_name)
            {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            function = direct_handle_tagged::<Tagged<Self>, Self>(
                cast::<TaggedUnion<UnionJSFunctionJSBoundFunction>, Tagged<Self>, Self, UnionJSFunctionJSBoundFunction>(
                    Self::bound_target_function(function.arrow().arrow().arrow()),
                ),
                isolate,
            );
        }
        if is_js_wrapped_function_heap_object(Self::bound_target_function(function.arrow().arrow().arrow()).base) {
            let target = DirectHandle::<JSWrappedFunction>::with_object(
                cast::<
                    TaggedUnion<UnionJSFunctionJSBoundFunction>,
                    Tagged<JSWrappedFunction>,
                    JSWrappedFunction,
                    UnionJSFunctionJSBoundFunction,
                >(Self::bound_target_function(function.arrow().arrow().arrow())),
                isolate,
            );
            let mut name = Handle::<String>::new();
            if !JSWrappedFunction::get_name(isolate, target).to(&raw mut name) {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return FactoryBase::<Factory>::new_cons_string_left_handle(
                factory as *mut FactoryBase<Factory>,
                target_name,
                name,
                AllocationType::Young,
            );
        }
        if is_js_function_heap_object(Self::bound_target_function(function.arrow().arrow().arrow()).base) {
            let target = DirectHandle::<JSFunction>::with_object(
                cast::<
                    TaggedUnion<UnionJSFunctionJSBoundFunction>,
                    Tagged<JSFunction>,
                    JSFunction,
                    UnionJSFunctionJSBoundFunction,
                >(Self::bound_target_function(function.arrow().arrow().arrow())),
                isolate,
            );
            let mut name = JSFunction::get_name(isolate, target);
            return FactoryBase::<Factory>::new_cons_string_left_handle(
                factory as *mut FactoryBase<Factory>,
                target_name,
                name,
                AllocationType::Young,
            );
        }
        // This will omit the proper target name for bound JSProxies.
        MaybeHandle::from_handle::<String>(target_name)
    }

    pub unsafe fn get_length(isolate: *mut Isolate, mut function: DirectHandle<Self>) -> Maybe<u32> {
        let mut nof_bound_arguments = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            Self::bound_arguments(function.arrow().arrow().arrow()).arrow() as *const FixedArrayBase,
        ));
        while is_js_bound_function_heap_object(Self::bound_target_function(function.arrow().arrow().arrow()).base) {
            function = direct_handle_tagged::<Tagged<Self>, Self>(
                cast::<TaggedUnion<UnionJSFunctionJSBoundFunction>, Tagged<Self>, Self, UnionJSFunctionJSBoundFunction>(
                    Self::bound_target_function(function.arrow().arrow().arrow()),
                ),
                isolate,
            );
            // Make sure we never overflow {nof_bound_arguments}, the number of
            // arguments of a function is strictly limited by the max length of an
            // JSAarray, Smi::MAX_VALUE is thus a reasonably good overestimate.
            let mut length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                Self::bound_arguments(function.arrow().arrow().arrow()).arrow() as *const FixedArrayBase,
            ));
            if (Smi::MAX_VALUE as u32).wrapping_sub(nof_bound_arguments) > length {
                nof_bound_arguments = nof_bound_arguments.wrapping_add(length);
            } else {
                nof_bound_arguments = Smi::MAX_VALUE as u32;
            }
        }
        if is_js_wrapped_function_heap_object(Self::bound_target_function(function.arrow().arrow().arrow()).base) {
            let target = DirectHandle::<JSWrappedFunction>::with_object(
                cast::<
                    TaggedUnion<UnionJSFunctionJSBoundFunction>,
                    Tagged<JSWrappedFunction>,
                    JSWrappedFunction,
                    UnionJSFunctionJSBoundFunction,
                >(Self::bound_target_function(function.arrow().arrow().arrow())),
                isolate,
            );
            let mut target_length: u32 = 0;
            if !Maybe::<u32>::to(&JSWrappedFunction::get_length(isolate, target), &raw mut target_length) {
                return Maybe::from_null_maybe_type_null_maybe_type_3(NULL_MAYBE);
            }
            let mut length: u32 = 0;
            if target_length > nof_bound_arguments {
                length = target_length.wrapping_sub(nof_bound_arguments);
            }
            return just::<u32>(length);
        }
        // All non JSFunction targets get a direct property and don't use this
        // accessor.
        let target = DirectHandle::<JSFunction>::with_object(
            cast::<
                TaggedUnion<UnionJSFunctionJSBoundFunction>,
                Tagged<JSFunction>,
                JSFunction,
                UnionJSFunctionJSBoundFunction,
            >(Self::bound_target_function(function.arrow().arrow().arrow())),
            isolate,
        );
        let mut target_length = JSFunction::length(target.arrow().arrow().arrow());
        let mut length: u32 = 0;
        if target_length > nof_bound_arguments {
            length = target_length.wrapping_sub(nof_bound_arguments);
        }
        just::<u32>(length)
    }

    /// The bound function's string representation implemented according
    /// to ES6 section 19.2.3.5 Function.prototype.toString ( ).
    pub unsafe fn to_string(isolate: *mut Isolate, function: DirectHandle<Self>) -> DirectHandle<String> {
        DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::function_native_code_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ))
    }
}

impl JSWrappedFunction {
    pub unsafe fn get_name(isolate: *mut Isolate, function: DirectHandle<Self>) -> MaybeHandle<String> {
        stack_check!(isolate, MaybeHandle::<String>::new());
        let factory = Isolate::factory(isolate);
        let target_name = Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
            factory as *mut FactoryBase<Factory>,
        ));
        let target = DirectHandle::<JSReceiver>::with_object(
            <Tagged<JSReceiver>>::from_tagged_union::<UnionJSFunctionJSBoundFunction>(Self::wrapped_target_function(
                function.arrow().arrow().arrow(),
            )),
            isolate,
        );
        if is_js_bound_function_heap_object(target.deref().base) {
            return JSBoundFunction::get_name(
                isolate,
                direct_handle_tagged::<Tagged<JSBoundFunction>, JSBoundFunction>(
                    cast::<
                        TaggedUnion<UnionJSFunctionJSBoundFunction>,
                        Tagged<JSBoundFunction>,
                        JSBoundFunction,
                        UnionJSFunctionJSBoundFunction,
                    >(Self::wrapped_target_function(function.arrow().arrow().arrow())),
                    isolate,
                ),
            );
        } else if is_js_function_heap_object(target.deref().base) {
            return MaybeHandle::from_handle::<String>(JSFunction::get_name(
                isolate,
                direct_handle_tagged::<Tagged<JSFunction>, JSFunction>(
                    cast::<
                        TaggedUnion<UnionJSFunctionJSBoundFunction>,
                        Tagged<JSFunction>,
                        JSFunction,
                        UnionJSFunctionJSBoundFunction,
                    >(Self::wrapped_target_function(function.arrow().arrow().arrow())),
                    isolate,
                ),
            ));
        }
        // This will omit the proper target name for bound JSProxies.
        MaybeHandle::from_handle::<String>(target_name)
    }

    pub unsafe fn get_length(isolate: *mut Isolate, function: DirectHandle<Self>) -> Maybe<u32> {
        stack_check!(isolate, nothing_6());
        let target = DirectHandle::<JSReceiver>::with_object(
            <Tagged<JSReceiver>>::from_tagged_union::<UnionJSFunctionJSBoundFunction>(Self::wrapped_target_function(
                function.arrow().arrow().arrow(),
            )),
            isolate,
        );
        if is_js_bound_function_heap_object(target.deref().base) {
            return JSBoundFunction::get_length(
                isolate,
                direct_handle_tagged::<Tagged<JSBoundFunction>, JSBoundFunction>(
                    cast::<
                        TaggedUnion<UnionJSFunctionJSBoundFunction>,
                        Tagged<JSBoundFunction>,
                        JSBoundFunction,
                        UnionJSFunctionJSBoundFunction,
                    >(Self::wrapped_target_function(function.arrow().arrow().arrow())),
                    isolate,
                ),
            );
        }
        // All non JSFunction targets get a direct property and don't use this
        // accessor.
        just_move::<u32>(JSFunction::length(
            cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(target)
                .arrow()
                .arrow()
                .arrow(),
        ))
    }

    /// The wrapped function's string representation implemented according
    /// to ES6 section 19.2.3.5 Function.prototype.toString ( ).
    pub unsafe fn to_string(isolate: *mut Isolate, function: DirectHandle<Self>) -> DirectHandle<String> {
        DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::function_native_code_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ))
    }

    /// https://tc39.es/proposal-shadowrealm/#sec-wrappedfunctioncreate
    pub unsafe fn create(
        isolate: *mut Isolate,
        creation_context: DirectHandle<NativeContext>,
        mut value: DirectHandle<JSReceiver>,
    ) -> MaybeDirectHandle<Object> {
        // The value must be a callable according to the specification.
        // The intermediate wrapped functions are not user-visible. And calling a
        // wrapped function won't cause a side effect in the creation realm.
        // Unwrap here to avoid nested unwrapping at the call site.
        if is_js_wrapped_function_heap_object(value.deref().base) {
            let target_wrapped = cast::<DirectHandle<JSReceiver>, DirectHandle<Self>, Self, JSReceiver>(value);
            value = DirectHandle::<JSReceiver>::from_direct_handle_js_callable(direct_handle_tagged::<
                TaggedUnion<UnionJSFunctionJSBoundFunction>,
                UnionJSFunctionJSBoundFunction,
            >(
                Self::wrapped_target_function(target_wrapped.arrow().arrow().arrow()),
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
        let wrapped = Factory::new_js_wrapped_function(
            Isolate::factory(isolate),
            creation_context,
            DirectHandle::<Object>::from_direct_handle_js_receiver(value),
        );
        // 7. Let result be CopyNameAndLength(wrapped, Target, "wrapped").
        let is_abrupt = JSFunctionOrBoundFunctionOrWrappedFunction::copy_name_and_length(
            isolate,
            DirectHandle::<JSFunctionOrBoundFunctionOrWrappedFunction>::from_direct_handle_js_wrapped_function(wrapped),
            value,
            DirectHandle::<String>::new(),
            0,
        );
        // 8. If result is an Abrupt Completion, throw a TypeError exception.
        if is_abrupt.is_nothing() {
            if Isolate::is_execution_terminating(isolate) {
                return MaybeDirectHandle::new();
            }
            let exception = DirectHandle::<Object>::with_object_object(Isolate::exception(isolate), isolate);
            Isolate::clear_exception(isolate);
            // The type_error thrown is created with creation Realm's type_error
            // constructor instead of the executing Realm's.
            let type_error_function = DirectHandle::<JSFunction>::with_object(
                Context::type_error_function(creation_context.arrow().arrow().arrow() as *const Context),
                isolate,
            );
            let string = Object::no_side_effects_to_string(isolate, exception);
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_error_js_function::<DirectHandle<String>, String>(
                        Isolate::factory(isolate),
                        type_error_function,
                        MessageTemplate::CannotWrap,
                        string,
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
        // 9. Return wrapped.
        MaybeDirectHandle::<Object>::from_direct_handle_js_wrapped_function(wrapped)
    }
}

impl JSFunction {
    pub unsafe fn get_name(isolate: *mut Isolate, function: DirectHandle<Self>) -> Handle<String> {
        if SharedFunctionInfo::name_should_print_as_anonymous(Self::shared(function.arrow().arrow().arrow()).arrow()) {
            return Handle::from_handle::<InternalizedString>(FactoryBase::<Factory>::anonymous_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        handle::<Tagged<String>, String>(
            SharedFunctionInfo::name(Self::shared(function.arrow().arrow().arrow()).arrow()),
            isolate,
        )
    }

    pub unsafe fn ensure_closure_feedback_cell_array(isolate: *mut Isolate, function: DirectHandle<Self>) {
        let shared =
            DirectHandle::<SharedFunctionInfo>::with_object(Self::shared(function.arrow().arrow().arrow()), isolate);
        let has_closure_feedback_cell_array = Self::has_closure_feedback_cell_array(function.arrow().arrow().arrow())
            || Self::has_feedback_vector(function.arrow().arrow().arrow());
        if has_closure_feedback_cell_array {
            return;
        }
        // Many closure cell is used as a way to specify that there is no
        // feedback cell for this function and a new feedback cell has to be
        // allocated for this function. For ex: for eval functions, we have to create
        // a feedback cell and cache it along with the code. It is safe to use
        // many_closure_cell to indicate this because in regular cases, it should
        // already have a feedback_vector / feedback cell array allocated.
        let allocate_new_feedback_cell = Self::raw_feedback_cell(function.arrow().arrow().arrow()).base.base.eq(
            FactoryBase::<Factory>::many_closures_cell::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .deref()
            .base
            .base,
        );
        let feedback_cell_array = ClosureFeedbackCellArray::make(isolate, shared, AllocationType::Young);
        if allocate_new_feedback_cell {
            let feedback_cell = Factory::new_one_closure_cell(Isolate::factory(isolate), feedback_cell_array);
            // This is a rare case where we copy the dispatch entry from a JSFunction
            // to its FeedbackCell instead of the other way around.
            // TODO(42204201): investigate whether this can be avoided so that we only
            // ever copy a dispatch handle from a FeedbackCell to a JSFunction. That
            // would probably require refactoring the way JSFunctions are built so that
            // we always allocate a FeedbackCell up front (if needed).
            // The feedback cell should never contain context specialized code.
            FeedbackCell::set_dispatch_handle(
                feedback_cell.arrow().arrow().arrow(),
                Self::dispatch_handle(function.arrow().arrow().arrow()),
            );
            Self::set_raw_feedback_cell_release_store_tag(
                function.arrow().arrow().arrow(),
                feedback_cell.deref(),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            FeedbackCell::set_value_release_store_tag(
                Self::raw_feedback_cell(function.arrow().arrow().arrow()).arrow(),
                <TaggedUnion<UnionFeedbackVectorUndefined>>::from_tagged::<ClosureFeedbackCellArray>(
                    feedback_cell_array.deref(),
                ),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        // Initialize the interrupt budget when initializing the feedback cell with
        // the closure feedback cell for the first time, whether the feedback cell
        // itself is new or not.
        Self::set_interrupt_budget(
            function.arrow().arrow().arrow(),
            isolate,
            BudgetModification::Reset,
            optional::<CodeKind>::new_code_kind(),
        );
    }

    pub unsafe fn ensure_feedback_vector(
        isolate: *mut Isolate,
        function: DirectHandle<Self>,
        compiled_scope: *mut IsCompiledScope,
    ) {
        check!((*compiled_scope).is_compiled(), c"compiled_scope->is_compiled()");
        if Self::has_feedback_vector(function.arrow().arrow().arrow()) {
            return;
        }
        Self::create_and_attach_feedback_vector(isolate, function, compiled_scope);
    }

    pub unsafe fn create_and_attach_feedback_vector(
        isolate: *mut Isolate,
        function: DirectHandle<Self>,
        compiled_scope: *mut IsCompiledScope,
    ) {
        check!((*compiled_scope).is_compiled(), c"compiled_scope->is_compiled()");
        let shared =
            DirectHandle::<SharedFunctionInfo>::with_object(Self::shared(function.arrow().arrow().arrow()), isolate);
        Self::ensure_closure_feedback_cell_array(isolate, function);
        let closure_feedback_cell_array = DirectHandle::<ClosureFeedbackCellArray>::with_object(
            Self::closure_feedback_cell_array(function.arrow().arrow().arrow()),
            isolate,
        );
        DirectHandle::<FeedbackVector>::from_handle(FeedbackVector::make(
            isolate,
            shared,
            closure_feedback_cell_array,
            direct_handle_tagged::<Tagged<FeedbackCell>, FeedbackCell>(
                Self::raw_feedback_cell(function.arrow().arrow().arrow()),
                isolate,
            ),
            compiled_scope,
        ));
        // ensure_closure_feedback_cell_array should handle the special case where we need
        // to allocate a new feedback cell. Please look at comment in that function
        // for more details.
        Self::set_interrupt_budget(
            function.arrow().arrow().arrow(),
            isolate,
            BudgetModification::Raise,
            optional::<CodeKind>::new_code_kind(),
        );
        if (*V8_FLAGS.p()).profile_guided_optimization.to_bool()
            && (*V8_FLAGS.p()).profile_guided_optimization_for_empty_feedback_vector.to_bool()
            && *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FeedbackVector::length(
                Self::feedback_vector(function.arrow().arrow().arrow()).arrow(),
            )) == 0
        {
            if matches!(
                SharedFunctionInfo::cached_tiering_decision(Self::shared(function.arrow().arrow().arrow()).arrow()),
                CachedTieringDecision::EarlyMaglev
            ) {
                Self::request_optimization(
                    function.arrow().arrow().arrow(),
                    isolate,
                    CodeKind::MAGLEV,
                    ConcurrencyMode::Concurrent,
                );
            } else if matches!(
                SharedFunctionInfo::cached_tiering_decision(Self::shared(function.arrow().arrow().arrow()).arrow()),
                CachedTieringDecision::EarlyTurbofan
            ) {
                Self::request_optimization(
                    function.arrow().arrow().arrow(),
                    isolate,
                    CodeKind::TURBOFAN_JS,
                    ConcurrencyMode::Concurrent,
                );
            }
        }
    }

    /// Initializes the feedback cell of |function|. In lite mode, this would be
    /// initialized to the closure feedback cell array that holds the feedback
    /// cells for create closure calls from this function. In the regular mode,
    /// this allocates feedback vector.
    pub unsafe fn initialize_feedback_cell(
        isolate: *mut Isolate,
        function: DirectHandle<Self>,
        is_compiled_scope: *mut IsCompiledScope,
        reset_budget_for_feedback_allocation: bool,
    ) {
        if Self::has_feedback_vector(function.arrow().arrow().arrow()) {
            let _cmp = cmp_eq_impl_13::<u32, i32>(
                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FeedbackVector::length(
                    Self::feedback_vector(function.arrow().arrow().arrow()).arrow(),
                )),
                FeedbackMetadata::slot_count(
                    FeedbackVector::metadata(Self::feedback_vector(function.arrow().arrow().arrow()).arrow()).arrow(),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"function->feedback_vector()->length().value() == function->feedback_vector()->metadata()->slot_count()");
            return;
        }
        let has_closure_feedback_cell_array = Self::has_closure_feedback_cell_array(function.arrow().arrow().arrow());
        if has_closure_feedback_cell_array {
            check_eq_2!(*StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(Self::closure_feedback_cell_array(function.arrow().arrow().arrow()).arrow() as *const FixedArrayBase)), FeedbackMetadata::create_closure_slot_count(SharedFunctionInfo::feedback_metadata(Self::shared(function.arrow().arrow().arrow()).arrow()).arrow()) as u32, c"function->closure_feedback_cell_array()->ulength().value() == static_cast<uint32_t>(function->shared() ->feedback_metadata() ->create_closure_slot_count())");
        }
        // We also need a feedback vector for certain log events, collecting type
        // profile and more precise code coverage.
        let needs_feedback_vector = !(*V8_FLAGS.p()).lazy_feedback_allocation.to_bool()
            || (*V8_FLAGS.p()).log_function_events.to_bool()
            || !Isolate::is_best_effort_code_coverage(isolate)
            || !matches!(
                SharedFunctionInfo::cached_tiering_decision(Self::shared(function.arrow().arrow().arrow()).arrow()),
                CachedTieringDecision::Pending
            );
        if needs_feedback_vector {
            Self::create_and_attach_feedback_vector(isolate, function, is_compiled_scope);
        } else if has_closure_feedback_cell_array {
            // Initialize the interrupt budget to the feedback vector allocation budget
            // after a bytecode flush. We retain the closure feedback cell array on
            // bytecode flush, so reset_budget_for_feedback_allocation is used to reset
            // the budget in this case.
            if reset_budget_for_feedback_allocation {
                Self::set_interrupt_budget(
                    function.arrow().arrow().arrow(),
                    isolate,
                    BudgetModification::Reset,
                    optional::<CodeKind>::new_code_kind(),
                );
            }
        } else {
            Self::ensure_closure_feedback_cell_array(isolate, function);
        }
        // TODO(jgruber): Unduplicate these conditions from tiering-manager.cc.
        if !matches!(
            SharedFunctionInfo::cached_tiering_decision(Self::shared(function.arrow().arrow().arrow()).arrow()),
            CachedTieringDecision::Pending
        ) && can_compile_with_baseline(isolate, Self::shared(function.arrow().arrow().arrow()))
            && Self::active_tier_is_ignition(
                function.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
            )
        {
            if (*V8_FLAGS.p()).baseline_batch_compilation.to_bool() {
                BaselineBatchCompiler::enqueue_function(Isolate::baseline_batch_compiler(isolate), function);
            } else {
                let mut is_compiled_inner_scope = SharedFunctionInfo::is_compiled_scope_isolate(
                    Self::shared(function.arrow().arrow().arrow()).arrow(),
                    isolate,
                );
                Compiler::compile_baseline(
                    isolate,
                    function,
                    ClearExceptionFlag::CLEAR_EXCEPTION,
                    &raw mut is_compiled_inner_scope,
                );
            }
        }
    }
}

/// Trigger initial map change dependency and optionally create a new initial
/// map instead of the old one.
pub unsafe fn set_instance_prototype(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    old_initial_map: DirectHandle<Map>,
    prototype: DirectHandle<JSReceiver>,
) {
    // The function is already switched to a mode not containing initial map.
    // Complete any in-object slack tracking that is in progress at this point
    // because it is still tracking the old copy.
    if Map::is_inobject_slack_tracking_in_progress(old_initial_map.arrow().arrow().arrow()) {
        MapUpdater::complete_inobject_slack_tracking(isolate, old_initial_map.deref());
    }
    // Make sure the initial map stays for essential JavaScript function objects
    // (the bootstrapper active case) and for some less common cases like builtin
    // function subclassing, while keeping lazy initial maps mode for regular
    // functions.
    if Bootstrapper::is_active(Isolate::bootstrapper(isolate))
        || Map::instance_type(old_initial_map.arrow().arrow().arrow()) != instance_types::JS_OBJECT_TYPE
    {
        let new_map = DirectHandle::<Map>::from_handle(Map::copy(
            isolate,
            old_initial_map,
            c"SetInstancePrototype".as_ptr(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        JSFunction::set_initial_map(
            isolate,
            function,
            new_map,
            DirectHandleNullJSPrototype::from_direct_handle_js_receiver(prototype),
        );
    }
    // Deoptimize all code that embeds the previous initial map.
    DependentCode::deoptimize_dependency_groups_tagged::<Map>(
        isolate,
        old_initial_map.deref(),
        FlagsFooEnum::from_flag(DependentCode::INITIAL_MAP_CHANGED_GROUP),
    );
}

impl JSFunction {
    pub unsafe fn set_prototype(isolate: *mut Isolate, function: DirectHandle<Self>, value: DirectHandle<Object>) {
        let mut old_initial_map = DirectHandle::<Map>::new();
        // If the value is not a JSReceiver, switch to a Tuple2 mode where the
        // first field stores an initial map (if it exists) or an instance
        // prototype (the prototype used for constructing objects) and the second
        // field stores the non-instance prototype value. See
        // https://tc39.es/ecma262/#sec-ordinarycreatefromconstructor and
        // https://tc39.es/ecma262/#sec-getprototypefromconstructor.
        let new_instance_prototype: DirectHandle<JSReceiver>;
        if !is_js_receiver(value.deref_object()) {
            let mut pomd = PrototypeOrInitialMapData::new();
            if Self::try_get_prototype_or_initial_map(function.arrow().arrow().arrow(), &raw mut pomd) {
                if pomd.has_non_instance_prototype {
                    // The function is already in a non-instance prototype mode, changing
                    // the prototype value does not affect the state of initial map. Since
                    // we don't track constness of the non-instance prototype value, we
                    // just need to update the tuple.
                    Tuple2::set_value2(
                        pomd.non_instance_prototype_tuple.arrow(),
                        value.deref_object(),
                        RELAXED_STORE,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    return;
                }
                if pomd.has_initial_map {
                    old_initial_map = direct_handle_tagged::<Tagged<Map>, Map>(pomd.initial_map, isolate);
                }
            }
            // The function is currently in instance prototype mode or prototype is not
            // initialized yet, switch it to non-instance prototype mode by allocating
            // a Tuple2.
            new_instance_prototype = direct_handle_tagged::<Tagged<JSReceiver>, JSReceiver>(
                Self::get_intrinsic_default_proto(function.arrow().arrow().arrow()),
                isolate,
            );
            // optimize_as_prototype machinery is not required because this object is
            // already a prototype.
            let new_prototype_or_initial_map: DirectHandle<HeapObject>;
            if !old_initial_map.is_null()
                && Map::prototype(old_initial_map.arrow().arrow().arrow())
                    .base
                    .base
                    .eq(new_instance_prototype.deref().base.base)
            {
                // We are setting the same prototype value, so initial map does not
                // change.
                new_prototype_or_initial_map = DirectHandle::<HeapObject>::from_direct_handle_map(old_initial_map);
                // Bypass invalidation of the old initial map.
                old_initial_map = DirectHandle::<Map>::new();
            } else {
                new_prototype_or_initial_map =
                    DirectHandle::<HeapObject>::from_direct_handle_js_receiver(new_instance_prototype);
            }
            // Switch the function to non-instance prototype mode.
            let factory = Isolate::factory(isolate);
            let tuple = Factory::new_tuple2_relaxed_store_tag(
                factory,
                DirectHandle::<Object>::from_direct_handle_heap_object(new_prototype_or_initial_map),
                value,
                RELAXED_STORE,
                AllocationType::Young,
            );
            Self::set_prototype_or_initial_map(
                function.arrow().arrow().arrow(),
                <TaggedUnion<UnionMapTheHole>>::from_tagged::<Tuple2>(tuple.deref()),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            // New prototype value is a JSReceiver, i.e. instance prototype.
            new_instance_prototype = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(value);
            let mut raw_initial_map = <Tagged<Map>>::new();
            if Self::try_get_initial_map(function.arrow().arrow().arrow(), &raw mut raw_initial_map) {
                // Function has initial map.
                if Map::prototype(raw_initial_map.arrow()).base.base.eq(new_instance_prototype.deref().base.base) {
                    // We are setting the same prototype value, so initial map does not
                    // change. Just switch the function to instance prototype mode.
                    Self::set_prototype_or_initial_map(
                        function.arrow().arrow().arrow(),
                        <TaggedUnion<UnionMapTheHole>>::from_tagged::<Map>(raw_initial_map),
                        RELEASE_STORE,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    return;
                }
                // Old initial map can't be reused. Fall through to switch the function
                // to instance prototype mode.
                old_initial_map = direct_handle_tagged::<Tagged<Map>, Map>(raw_initial_map, isolate);
            }
            // Switch function to instance prototype mode and let the initial map
            // be created lazily when needed.
            Self::set_prototype_or_initial_map(
                function.arrow().arrow().arrow(),
                <TaggedUnion<UnionMapTheHole>>::from_tagged::<JSReceiver>(new_instance_prototype.deref()),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            if is_js_object_that_can_be_tracked_as_prototype_heap_object(new_instance_prototype.deref().base) {
                // Optimize as prototype to detach it from its transition tree.
                JSObject::optimize_as_prototype(
                    cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
                        new_instance_prototype,
                    ),
                    true,
                );
            }
        }
        if !old_initial_map.is_null() {
            // The function used to have initial map, notify the old initial map
            // users about the function's prototype change.
            set_instance_prototype(isolate, function, old_initial_map, new_instance_prototype);
        }
    }

    pub unsafe fn set_initial_map(
        isolate: *mut Isolate,
        function: DirectHandle<Self>,
        initial_map: DirectHandle<Map>,
        prototype: DirectHandleNullJSPrototype,
    ) {
        Self::set_initial_map_with_constructor(isolate, function, initial_map, prototype, function);
    }

    pub unsafe fn set_initial_map_with_constructor(
        isolate: *mut Isolate,
        function: DirectHandle<Self>,
        initial_map: DirectHandle<Map>,
        prototype: DirectHandleNullJSPrototype,
        constructor: DirectHandle<Self>,
    ) {
        if Map::prototype(initial_map.arrow().arrow().arrow()).base.base.ne(prototype.deref_2().base.base) {
            Map::set_prototype_isolate(isolate, initial_map, prototype, true);
        }
        Map::set_constructor(
            initial_map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(constructor.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Set initial map while keeping the instance/non-instance prototype mode
        // intact.
        let mut pomd = PrototypeOrInitialMapData::new();
        if Self::try_get_prototype_or_initial_map(function.arrow().arrow().arrow(), &raw mut pomd)
            && pomd.has_non_instance_prototype
        {
            Tuple2::set_value1(
                pomd.non_instance_prototype_tuple.arrow(),
                TaggedObject::from_tagged_impl(initial_map.deref().base.base),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::set_prototype_or_initial_map(
                function.arrow().arrow().arrow(),
                <TaggedUnion<UnionMapTheHole>>::from_tagged::<Map>(initial_map.deref()),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        if (*V8_FLAGS.p()).log_maps.to_bool() {
            if (*V8_FLAGS.p()).log.to_bool() {
                V8FileLogger::map_event(
                    Isolate::v8_file_logger(isolate),
                    c"InitialMap".as_ptr(),
                    DirectHandle::<Map>::new(),
                    initial_map,
                    rt::EMPTY.as_ptr(),
                    DirectHandle::<HeapObject>::from_handle_string(SharedFunctionInfo::debug_name(
                        isolate,
                        direct_handle_tagged::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
                            Self::shared(function.arrow().arrow().arrow()),
                            isolate,
                        ),
                        StrongAlias::<AllowAllocationTag, bool>::from_move(true),
                    )),
                );
            }
        }
    }

    pub unsafe fn ensure_has_initial_map(isolate: *mut Isolate, function: DirectHandle<Self>) {
        if Self::has_initial_map(function.arrow().arrow().arrow()) {
            return;
        }
        let expected_nof_properties = Self::calculate_expected_nof_properties(isolate, function);
        // {calculate_expected_nof_properties} can have had the side effect of creating
        // the initial map (e.g. it could have triggered an optimized compilation
        // whose dependency installation reentered {ensure_has_initial_map}).
        if Self::has_initial_map(function.arrow().arrow().arrow()) {
            return;
        }
        // Create a new map with the size and number of in-object properties suggested
        // by the function.
        let instance_type: InstanceType = if is_resumable_function(SharedFunctionInfo::kind(
            Self::shared(function.arrow().arrow().arrow()).arrow(),
        )) {
            if is_async_generator_function(SharedFunctionInfo::kind(
                Self::shared(function.arrow().arrow().arrow()).arrow(),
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
        Self::calculate_instance_size_helper(
            instance_type,
            0,
            expected_nof_properties,
            &raw mut instance_size,
            &raw mut inobject_properties,
        );
        let creation_context =
            DirectHandle::<NativeContext>::with_object(Self::native_context(function.arrow().arrow().arrow()), isolate);
        let map = Factory::new_contextful_map_native_context(
            Isolate::factory(isolate),
            creation_context,
            instance_type,
            instance_size,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            inobject_properties,
            AllocationType::Map,
        );
        // Fetch or allocate prototype.
        let prototype: DirectHandle<JSReceiver>;
        if Self::has_instance_prototype(function.arrow().arrow().arrow()) {
            prototype = direct_handle_tagged::<Tagged<JSReceiver>, JSReceiver>(
                Self::instance_prototype(function.arrow().arrow().arrow()),
                isolate,
            );
            Map::set_prototype(
                map.arrow().arrow().arrow(),
                TaggedJSPrototype::from_tagged::<JSReceiver>(prototype.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            prototype = DirectHandle::<JSReceiver>::from_direct_handle_js_object(Factory::new_function_prototype(
                Isolate::factory(isolate),
                function,
            ));
            Map::set_prototype_isolate(
                isolate,
                map,
                DirectHandleNullJSPrototype::from_direct_handle_js_receiver(prototype),
                true,
            );
        }
        // Finally link initial map and constructor function.
        // This is a CHECK since the prototype could be Null according to the type
        // system.
        // TODO(leszeks): Figure out if this CHECK is needed.
        check!(is_js_receiver_heap_object(prototype.deref().base), c"IsJSReceiver(*prototype)");
        // Initialize slack tracking before publishing the map to concurrent readers.
        Map::start_inobject_slack_tracking(map.arrow().arrow().arrow());
        Self::set_initial_map(
            isolate,
            function,
            map,
            DirectHandleNullJSPrototype::from_direct_handle_js_receiver(prototype),
        );
    }
}

pub unsafe fn fast_initialize_derived_map(
    isolate: *mut Isolate,
    new_target: DirectHandle<JSFunction>,
    constructor: DirectHandle<JSFunction>,
    constructor_initial_map: DirectHandle<Map>,
) -> bool {
    // Use the default intrinsic prototype instead.
    if !JSFunction::has_prototype_slot(new_target.arrow().arrow().arrow()) {
        return false;
    }
    // Check that |function|'s initial map still in sync with the |constructor|,
    // otherwise we must create a new initial map for |function|.
    if JSFunction::has_initial_map(new_target.arrow().arrow().arrow())
        && Map::get_constructor(JSFunction::initial_map(new_target.arrow().arrow().arrow()).arrow())
            .base
            .eq(constructor.deref().base.base)
    {
        return true;
    }
    let instance_type = Map::instance_type(constructor_initial_map.arrow().arrow().arrow());
    // Create a new map with the size and number of in-object properties
    // suggested by |function|.

    // Link initial map and constructor function if the new.target is actually a
    // subclass constructor.
    if !is_derived_constructor(SharedFunctionInfo::kind(JSFunction::shared(new_target.arrow().arrow().arrow()).arrow()))
    {
        return false;
    }
    let mut instance_size: i32 = 0;
    let mut in_object_properties: i32 = 0;
    let embedder_fields = JSObject::get_embedder_field_count_with_map(constructor_initial_map.deref());
    // Constructor expects certain number of in-object properties to be in the
    // object. However, calculate_expected_nof_properties() may return smaller value
    // if 1) the constructor is not in the prototype chain of new_target, or
    // 2) the prototype chain is modified during iteration, or 3) compilation
    // failure occur during prototype chain iteration.
    // So we take the maximum of two values.
    let expected_nof_properties =
        (SharedFunctionInfo::expected_nof_properties(JSFunction::shared(constructor.arrow().arrow().arrow()).arrow())
            as i32)
            .max(JSFunction::calculate_expected_nof_properties(isolate, new_target));
    JSFunction::calculate_instance_size_helper(
        instance_type,
        embedder_fields,
        expected_nof_properties,
        &raw mut instance_size,
        &raw mut in_object_properties,
    );
    let pre_allocated = Map::get_in_object_properties(constructor_initial_map.arrow().arrow().arrow())
        .wrapping_sub(Map::unused_property_fields(constructor_initial_map.arrow().arrow().arrow()));
    check_le_2!(
        Map::used_instance_size(constructor_initial_map.arrow().arrow().arrow()),
        instance_size,
        c"constructor_initial_map->UsedInstanceSize() <= instance_size"
    );
    let unused_property_fields = in_object_properties.wrapping_sub(pre_allocated);
    let map = DirectHandle::<Map>::from_handle(Map::copy_initial_map_with_instance_size(
        isolate,
        constructor_initial_map,
        instance_size,
        in_object_properties,
        unused_property_fields,
    ));
    Map::set_new_target_is_base(map.arrow().arrow().arrow(), false);
    // Initialize slack tracking before publishing the map to concurrent readers.
    Map::set_construction_counter(map.arrow().arrow().arrow(), Map::NO_SLACK_TRACKING);
    Map::start_inobject_slack_tracking(map.arrow().arrow().arrow());
    let prototype = DirectHandle::<JSReceiver>::with_object(
        JSFunction::instance_prototype(new_target.arrow().arrow().arrow()),
        isolate,
    );
    JSFunction::set_initial_map_with_constructor(
        isolate,
        new_target,
        map,
        DirectHandleNullJSPrototype::from_direct_handle_js_receiver(prototype),
        constructor,
    );
    true
}

impl JSFunction {
    pub unsafe fn get_derived_map(
        isolate: *mut Isolate,
        constructor: DirectHandle<Self>,
        new_target: DirectHandle<JSReceiver>,
    ) -> MaybeHandle<Map> {
        Self::ensure_has_initial_map(isolate, constructor);
        let mut constructor_initial_map =
            DirectHandle::<Map>::with_object(Self::initial_map(constructor.arrow().arrow().arrow()), isolate);
        if new_target.deref().base.base.eq(constructor.deref().base.base) {
            return MaybeHandle::from_handle::<Map>(indirect_handle_with_isolate::<Map>(
                constructor_initial_map,
                isolate,
            ));
        }
        // Fast case, new.target is a subclass of constructor. The map is cacheable
        // (and may already have been cached). new.target.prototype is guaranteed to
        // be a JSReceiver.
        let new_target_instance_type =
            Map::instance_type(HeapObject::map(new_target.arrow().arrow().arrow() as *const HeapObject).arrow());
        if is_js_function(new_target_instance_type) {
            let function = cast::<DirectHandle<JSReceiver>, DirectHandle<Self>, Self, JSReceiver>(new_target);
            if fast_initialize_derived_map(isolate, function, constructor, constructor_initial_map) {
                return MaybeHandle::from_handle::<Map>(handle::<Tagged<Map>, Map>(
                    Self::initial_map(function.arrow().arrow().arrow()),
                    isolate,
                ));
            }
        }
        // Slow path, new.target is either a proxy object or can't cache the map.
        // new.target.prototype is not guaranteed to be a JSReceiver, and may need to
        // fall back to the intrinsicDefaultProto.
        let mut prototype = DirectHandle::<Object>::new();
        if is_js_function(new_target_instance_type)
            && Self::has_prototype_slot(
                cast::<DirectHandle<JSReceiver>, DirectHandle<Self>, Self, JSReceiver>(new_target)
                    .arrow()
                    .arrow()
                    .arrow(),
            )
        {
            let function = cast::<DirectHandle<JSReceiver>, DirectHandle<Self>, Self, JSReceiver>(new_target);
            // Make sure the new.target.prototype is cached.
            Self::ensure_has_initial_map(isolate, function);
            prototype = DirectHandle::<Object>::from_direct_handle_js_any(direct_handle_tagged::<
                TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                UnionHeapNumberBigInt,
            >(
                Self::prototype(function.arrow().arrow().arrow()),
                isolate,
            ));
        } else {
            // The new.target is a constructor but it's not a JSFunction with
            // a prototype slot, so get the prototype property.
            let prototype_string = DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::prototype_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            );
            if !JSReceiver::get_property(
                isolate,
                new_target,
                DirectHandle::<Name>::from_direct_handle(prototype_string),
            )
            .to_direct_handle(&raw mut prototype)
            {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // The above prototype lookup might change the constructor and its
            // prototype, hence we have to reload the initial map.
            Self::ensure_has_initial_map(isolate, constructor);
            constructor_initial_map = direct_handle_tagged::<Tagged<Map>, Map>(
                Self::initial_map(constructor.arrow().arrow().arrow()),
                isolate,
            );
        }
        // If prototype is not a JSReceiver, fetch the intrinsicDefaultProto from the
        // correct realm. Rather than directly fetching the .prototype, we fetch the
        // constructor that points to the .prototype. This relies on
        // constructor.prototype being FROZEN for those constructors.
        if !is_js_receiver(prototype.deref_object()) {
            let mut native_context = DirectHandle::<NativeContext>::new();
            if !JSReceiver::get_function_realm(new_target).to(&raw mut native_context) {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            let maybe_index = DirectHandle::<Object>::from_handle(JSReceiver::get_data_property_isolate(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_function(constructor),
                DirectHandle::<Name>::from_handle_symbol(
                    FactoryBase::<Factory>::native_context_index_symbol::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                StrongAlias::<AllowAllocationTag, bool>::from_move(true),
            ));
            let index = ContextField::field(if HeapObject::is_smi_object(maybe_index.deref_object()) {
                Smi::to_int(maybe_index.deref_object())
            } else {
                ContextField::OBJECT_FUNCTION_INDEX as i32
            } as u32);
            let mut maybe_realm_constructor = DirectHandle::<Object>::with_object_object(
                Context::get_no_cell(native_context.arrow().arrow().arrow() as *mut Context, index as i32),
                isolate,
            );
            if is_undefined_object(maybe_realm_constructor.deref_object()) {
                // The constructor might belong to a lazily initialized part of the
                // context. Try to initialize it.
                Bootstrapper::initialize_lazy_part_of_context(Isolate::bootstrapper(isolate), native_context, index);
                maybe_realm_constructor = direct_handle_tagged::<TaggedObject, Object>(
                    Context::get_no_cell(native_context.arrow().arrow().arrow() as *mut Context, index as i32),
                    isolate,
                );
            }
            let mut realm_constructor = DirectHandle::<Self>::new();
            if !try_cast_object_direct_handle::<Self, (), (), (), ()>(
                maybe_realm_constructor,
                &raw mut realm_constructor,
            ) {
                fatal!(c"Context does not have a constructor at index %d".as_ptr(), index as i32);
            }
            prototype = DirectHandle::<Object>::from_direct_handle_js_any(direct_handle_tagged::<
                TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                UnionHeapNumberBigInt,
            >(
                Self::prototype(realm_constructor.arrow().arrow().arrow()),
                isolate,
            ));
        }
        MaybeHandle::from_handle::<Map>(Map::get_derived_map(
            isolate,
            constructor_initial_map,
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(prototype),
        ))
    }
}

const _: () = assert!(
    ContextField::BIGINT64_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + ElementsKind::BIGINT64_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::BIGUINT64_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + ElementsKind::BIGUINT64_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::FLOAT16_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + ElementsKind::FLOAT16_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::FLOAT32_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + ElementsKind::FLOAT32_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::FLOAT64_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + ElementsKind::FLOAT64_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::INT16_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + ElementsKind::INT16_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::INT32_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + ElementsKind::INT32_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::INT8_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + ElementsKind::INT8_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::RAB_GSAB_BIGINT64_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + ElementsKind::BIGINT64_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::RAB_GSAB_BIGUINT64_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + ElementsKind::BIGUINT64_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::RAB_GSAB_FLOAT16_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + ElementsKind::FLOAT16_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::RAB_GSAB_FLOAT32_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + ElementsKind::FLOAT32_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::RAB_GSAB_FLOAT64_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + ElementsKind::FLOAT64_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::RAB_GSAB_INT16_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + ElementsKind::INT16_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::RAB_GSAB_INT32_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + ElementsKind::INT32_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::RAB_GSAB_INT8_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + ElementsKind::INT8_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::RAB_GSAB_UINT16_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + ElementsKind::UINT16_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::RAB_GSAB_UINT32_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + ElementsKind::UINT32_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::RAB_GSAB_UINT8_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + ElementsKind::UINT8_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::RAB_GSAB_UINT8_CLAMPED_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + ElementsKind::UINT8_CLAMPED_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::UINT16_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + ElementsKind::UINT16_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::UINT32_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + ElementsKind::UINT32_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::UINT8_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + ElementsKind::UINT8_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    ContextField::UINT8_CLAMPED_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + ElementsKind::UINT8_CLAMPED_ELEMENTS as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

pub unsafe fn typed_array_elements_kind_to_constructor_index(elements_kind: ElementsKind) -> i32 {
    Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + elements_kind as i32
        - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
}

pub unsafe fn typed_array_elements_kind_to_rab_gsab_ctor_index(elements_kind: ElementsKind) -> i32 {
    Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + elements_kind as i32
        - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
}

impl JSFunction {
    /// Like get_derived_map, but returns a map with a RAB / GSAB ElementsKind.
    pub unsafe fn get_derived_rab_gsab_typed_array_map(
        isolate: *mut Isolate,
        constructor: DirectHandle<Self>,
        new_target: DirectHandle<JSReceiver>,
    ) -> MaybeDirectHandle<Map> {
        let maybe_map =
            MaybeDirectHandle::<Map>::from_maybe_handle(Self::get_derived_map(isolate, constructor, new_target));
        let mut map = DirectHandle::<Map>::new();
        if !maybe_map.to_handle(&raw mut map) {
            return MaybeDirectHandle::new();
        }
        let context = Context::native_context(Isolate::context(isolate).arrow());
        let mut ctor_index =
            typed_array_elements_kind_to_constructor_index(Map::elements_kind(map.arrow().arrow().arrow()));
        if new_target.deref().base.base.eq(Context::get_no_cell(context.arrow() as *mut Context, ctor_index).base) {
            ctor_index =
                typed_array_elements_kind_to_rab_gsab_ctor_index(Map::elements_kind(map.arrow().arrow().arrow()));
            return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<Tagged<Map>, Map>(
                cast::<TaggedObject, Tagged<Map>, Map, Object>(Context::get_no_cell(
                    context.arrow() as *mut Context,
                    ctor_index,
                )),
                isolate,
            ));
        }
        // This only happens when subclassing TypedArrays. Create a new map with the
        // corresponding RAB / GSAB ElementsKind. Note: the map is not cached and
        // reused -> every array gets a unique map, making ICs slow.
        let rab_gsab_map = DirectHandle::<Map>::from_handle(Map::copy(
            isolate,
            map,
            c"RAB / GSAB".as_ptr(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        Map::set_elements_kind(
            rab_gsab_map.arrow().arrow().arrow(),
            get_corresponding_rab_gsab_elements_kind(Map::elements_kind(map.arrow().arrow().arrow())),
        );
        MaybeDirectHandle::from_direct_handle(rab_gsab_map)
    }

    /// Like get_derived_map, but can be used for DataViews for retrieving / creating
    /// a map with a JS_RAB_GSAB_DATA_VIEW instance type.
    pub unsafe fn get_derived_rab_gsab_data_view_map(
        isolate: *mut Isolate,
        new_target: DirectHandle<JSReceiver>,
    ) -> MaybeDirectHandle<Map> {
        let context = DirectHandle::<Context>::with_object(
            <Tagged<Context>>::from_tagged::<NativeContext>(Context::native_context(Isolate::context(isolate).arrow())),
            isolate,
        );
        let constructor =
            DirectHandle::<Self>::with_object(Context::data_view_fun(context.arrow().arrow().arrow()), isolate);
        let maybe_map =
            MaybeDirectHandle::<Map>::from_maybe_handle(Self::get_derived_map(isolate, constructor, new_target));
        let mut map = DirectHandle::<Map>::new();
        if !maybe_map.to_handle(&raw mut map) {
            return MaybeDirectHandle::new();
        }
        if map.deref().base.base.eq(Self::initial_map(constructor.arrow().arrow().arrow()).base.base) {
            return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<Tagged<Map>, Map>(
                cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::js_rab_gsab_data_view_map(
                    context.arrow().arrow().arrow(),
                )),
                isolate,
            ));
        }
        // This only happens when subclassing DataViews. Create a new map with the
        // JS_RAB_GSAB_DATA_VIEW instance type. Note: the map is not cached and
        // reused -> every data view gets a unique map, making ICs slow.
        let rab_gsab_map = DirectHandle::<Map>::from_handle(Map::copy(
            isolate,
            map,
            c"RAB / GSAB".as_ptr(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        Map::set_instance_type(rab_gsab_map.arrow().arrow().arrow(), instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE);
        MaybeDirectHandle::from_direct_handle(rab_gsab_map)
    }

    /// If slack tracking is active, it computes instance size of the initial map
    /// with minimum permissible object slack.  If it is not active, it simply
    /// returns the initial map's instance size.
    pub unsafe fn compute_instance_size_with_min_slack(this: *mut Self, isolate: *mut Isolate) -> i32 {
        check!(Self::has_initial_map(this), c"has_initial_map()");
        if Map::is_inobject_slack_tracking_in_progress(Self::initial_map(this).arrow()) {
            let slack = Map::compute_min_object_slack(Self::initial_map(this).arrow(), isolate);
            return Map::instance_size_from_slack(Self::initial_map(this).arrow(), slack);
        }
        Map::instance_size(Self::initial_map(this).arrow())
    }

    pub unsafe fn debug_name_c_str(this: *mut Self) -> UniquePtrI8Array {
        SharedFunctionInfo::debug_name_c_str(Self::shared(this).arrow())
    }

    pub unsafe fn print_name(this: *mut Self, out: *mut IOFILE) {
        print_f_io_file(out, c"%s".as_ptr(), rt::va!(rt::scoped(Self::debug_name_c_str(this)).0.get()));
    }
}

pub unsafe fn use_fast_function_name_lookup(isolate: *mut Isolate, map: Tagged<Map>) -> bool {
    if Map::number_of_own_descriptors(map.arrow()) < JSFunction::MIN_DESCRIPTORS_FOR_FAST_BIND_AND_WRAP {
        return false;
    }
    let mut value = TaggedHeapObject::new();
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let descriptors = Map::instance_descriptors(map.arrow());
    let name_index = InternalIndex::new(JSFunction::NAME_DESCRIPTOR_INDEX as usize);
    if DescriptorArray::get_key(descriptors.arrow(), name_index).base.base.ne(roots.name_string().base.base.base)
        || !DescriptorArray::get_value(descriptors.arrow(), name_index).base.get_heap_object_if_strong_isolate::<{
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK
        }>(isolate, &raw mut value)
    {
        return false;
    }
    is_accessor_info_heap_object(value)
}

impl JSFunction {
    /// The function's name if it is configured, otherwise shared function info
    /// debug name.
    pub unsafe fn get_debug_name(
        isolate: *mut Isolate,
        function: DirectHandle<Self>,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) -> DirectHandle<String> {
        // Below we use the same fast-path that we already established for
        // Function.prototype.bind(), where we avoid a slow "name" property
        // lookup if the DescriptorArray for the |function| still has the
        // "name" property at the original spot and that property is still
        // implemented via an AccessorInfo (which effectively means that
        // it must be the function_name_getter).
        if !use_fast_function_name_lookup(
            isolate,
            HeapObject::map(function.arrow().arrow().arrow() as *const HeapObject),
        ) {
            // Normally there should be an else case for the fast-path check
            // above, which should invoke JSFunction::GetName(), since that's
            // what the function_name_getter does, however get_data_property() has
            // never invoked accessors and thus always returned undefined for
            // JSFunction where the "name" property is untouched, so we retain
            // that exact behavior and go with SharedFunctionInfo::debug_name()
            // in case of the fast-path.
            let name = DirectHandle::<Object>::from_handle(JSReceiver::get_data_property_isolate(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_function(function),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::name_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                allow_allocation,
            ));
            if is_string(name.deref_object()) {
                return cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(name);
            }
        }
        DirectHandle::from_handle(SharedFunctionInfo::debug_name(
            isolate,
            direct_handle_tagged::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
                Self::shared(function.arrow().arrow().arrow()),
                isolate,
            ),
            allow_allocation,
        ))
    }

    /// ES6 section 9.2.11 SetFunctionName
    /// Because of the way this abstract operation is used in the spec,
    /// it should never fail, but in practice it will fail if the generated
    /// function name's length exceeds String::MAX_LENGTH.
    pub unsafe fn set_name(
        isolate: *mut Isolate,
        function: DirectHandle<Self>,
        name: DirectHandle<Name>,
        prefix: DirectHandle<String>,
    ) -> bool {
        let mut function_name = DirectHandle::<String>::new();
        if !Name::to_function_name(isolate, name).to(&raw mut function_name) {
            return false;
        }
        if String::length(prefix.arrow().arrow().arrow()) > 0 {
            rt::local!(builder = IncrementalStringBuilder::construct(isolate));
            IncrementalStringBuilder::append_string_string(builder, prefix);
            IncrementalStringBuilder::append_character(builder, b' ');
            IncrementalStringBuilder::append_string_string(builder, function_name);
            if !IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to(&raw mut function_name) {
                return false;
            }
        }
        if JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_function(function),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::name_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle(function_name),
            DONT_ENUM | READ_ONLY,
        )
        .is_empty()
        {
            return false;
        }
        true
    }
}

pub unsafe fn native_code_function_source_string(
    isolate: *mut Isolate,
    shared_info: DirectHandle<SharedFunctionInfo>,
    should_throw: ShouldThrow,
) -> MaybeDirectHandle<String> {
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    IncrementalStringBuilder::append_c_string_literal::<10, 10>(builder, rt::literal(b"function \0"));
    IncrementalStringBuilder::append_string_string(
        builder,
        direct_handle_tagged::<Tagged<String>, String>(
            SharedFunctionInfo::name(shared_info.arrow().arrow().arrow()),
            isolate,
        ),
    );
    IncrementalStringBuilder::append_c_string_literal::<21, 21>(builder, rt::literal(b"() { [native code] }\0"));
    IncrementalStringBuilder::finish(builder, should_throw)
}

impl JSFunction {
    /// The function's string representation implemented according to
    /// ES6 section 19.2.3.5 Function.prototype.toString ( ).
    pub unsafe fn to_string(
        isolate: *mut Isolate,
        function: DirectHandle<Self>,
        should_throw: ShouldThrow,
    ) -> MaybeDirectHandle<String> {
        let shared_info =
            DirectHandle::<SharedFunctionInfo>::with_object(Self::shared(function.arrow().arrow().arrow()), isolate);
        // Check if {function} should hide its source code.
        if !SharedFunctionInfo::is_user_java_script(shared_info.arrow().arrow().arrow()) {
            return native_code_function_source_string(isolate, shared_info, should_throw);
        }
        if is_class_constructor(SharedFunctionInfo::kind(shared_info.arrow().arrow().arrow())) {
            // Check if we should print {function} as a class.
            let maybe_class_positions = DirectHandle::<Object>::from_handle(JSReceiver::get_data_property_isolate(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_function(function),
                DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::class_positions_symbol::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                StrongAlias::<AllowAllocationTag, bool>::from_move(true),
            ));
            if is_class_positions(maybe_class_positions.deref_object()) {
                let class_positions = cast::<TaggedObject, Tagged<ClassPositions>, ClassPositions, Object>(
                    maybe_class_positions.deref_object(),
                );
                let start_position = ClassPositions::start(class_positions.arrow());
                let end_position = ClassPositions::end(class_positions.arrow());
                let script_source = Handle::<String>::with_object(
                    cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(Script::source(
                        cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                            shared_info.arrow().arrow().arrow(),
                        ))
                        .arrow(),
                    )),
                    isolate,
                );
                return MaybeDirectHandle::from_handle::<String>(Factory::new_sub_string_handle(
                    Isolate::factory(isolate),
                    script_source,
                    start_position as u32,
                    end_position as u32,
                ));
            }
        }
        // Check if we have source code for the {function}.
        if !SharedFunctionInfo::has_source_code(shared_info.arrow().arrow().arrow())
            || SharedFunctionInfo::start_position(shared_info.arrow().arrow().arrow())
                == SharedFunctionInfo::end_position(shared_info.arrow().arrow().arrow())
        {
            return native_code_function_source_string(isolate, shared_info, should_throw);
        }
        if SharedFunctionInfo::function_token_position(shared_info.arrow().arrow().arrow()) == NO_SOURCE_POSITION {
            // If the function token position isn't valid, return [native code] to
            // ensure calling eval on the returned source code throws rather than
            // giving inconsistent call behaviour.
            Isolate::count_usage(isolate, UseCounterFeature::FunctionTokenOffsetTooLongForToString);
            return native_code_function_source_string(isolate, shared_info, should_throw);
        }
        MaybeDirectHandle::from_handle::<String>(cast::<Handle<Object>, Handle<String>, String, Object>(
            SharedFunctionInfo::get_source_code_harmony(isolate, shared_info),
        ))
    }

    /// Calculate the instance size and in-object properties count.
    /// {calculate_expected_nof_properties} can trigger compilation.
    pub unsafe fn calculate_expected_nof_properties(isolate: *mut Isolate, function: DirectHandle<Self>) -> i32 {
        let mut expected_nof_properties: i32 = 0;
        {
            rt::local!(
                iter = PrototypeIterator::construct(
                    isolate,
                    DirectHandle::<JSReceiver>::from_direct_handle_js_function(function),
                    WhereToStart::StartAtReceiver,
                    WhereToEnd::END_AT_NULL
                )
            );
            while !PrototypeIterator::is_at_end(iter) {
                let current = PrototypeIterator::get_current_with_iterator::<JSReceiver>(iter);
                if !is_js_function_heap_object(current.deref().base) {
                    break;
                }
                let func = cast::<DirectHandle<JSReceiver>, DirectHandle<Self>, Self, JSReceiver>(current);
                // The super constructor should be compiled for the number of expected
                // properties to be available.
                let shared = DirectHandle::<SharedFunctionInfo>::with_object(
                    Self::shared(func.arrow().arrow().arrow()),
                    isolate,
                );
                let mut is_compiled_scope =
                    SharedFunctionInfo::is_compiled_scope_isolate(shared.arrow().arrow().arrow(), isolate);
                if is_compiled_scope.is_compiled()
                    || Compiler::compile(isolate, func, ClearExceptionFlag::CLEAR_EXCEPTION, &raw mut is_compiled_scope)
                {
                    let count = SharedFunctionInfo::expected_nof_properties(shared.arrow().arrow().arrow()) as i32;
                    // Check that the estimate is sensible.
                    if expected_nof_properties <= JSObject::MAX_IN_OBJECT_PROPERTIES - count {
                        expected_nof_properties += count;
                    } else {
                        return JSObject::MAX_IN_OBJECT_PROPERTIES;
                    }
                } else {
                    // In case there was a compilation error proceed iterating in case there
                    // will be a builtin function in the prototype chain that requires
                    // certain number of in-object properties.
                }
                PrototypeIterator::advance(iter);
            }
        }
        // Inobject slack tracking will reclaim redundant inobject space
        // later, so we can afford to adjust the estimate generously,
        // meaning we over-allocate by at least 8 slots in the beginning.
        if expected_nof_properties > 0 {
            expected_nof_properties = expected_nof_properties.wrapping_add(8);
            if expected_nof_properties > JSObject::MAX_IN_OBJECT_PROPERTIES {
                expected_nof_properties = JSObject::MAX_IN_OBJECT_PROPERTIES;
            }
        }
        expected_nof_properties
    }

    pub unsafe fn calculate_instance_size_helper(
        instance_type: InstanceType,
        mut requested_embedder_fields: i32,
        requested_in_object_properties: i32,
        instance_size: *mut i32,
        in_object_properties: *mut i32,
    ) {
        let header_size = JSObject::get_header_size_instance_type(instance_type);
        requested_embedder_fields = requested_embedder_fields.wrapping_mul(EMBEDDER_DATA_SLOT_SIZE_IN_TAGGED_SLOTS);
        let max_nof_fields = JSObject::MAX_INSTANCE_SIZE.wrapping_sub(header_size) >> TAGGED_SIZE_LOG2;
        let _cmp = cmp_le_impl_i32(max_nof_fields, JSObject::MAX_IN_OBJECT_PROPERTIES);
        rt::check!(_cmp, v8_fatal, c"max_nof_fields <= JSObject::kMaxInObjectProperties");
        check_le_3!(
            requested_embedder_fields as u32,
            max_nof_fields as u32,
            c"static_cast<unsigned>(requested_embedder_fields) <= static_cast<unsigned>(max_nof_fields)"
        );
        *in_object_properties =
            requested_in_object_properties.min(max_nof_fields.wrapping_sub(requested_embedder_fields));
        *instance_size =
            header_size.wrapping_add(requested_embedder_fields.wrapping_add(*in_object_properties) << TAGGED_SIZE_LOG2);
        check_eq!(
            *in_object_properties,
            ((*instance_size).wrapping_sub(header_size) >> TAGGED_SIZE_LOG2).wrapping_sub(requested_embedder_fields),
            c"*in_object_properties == ((*instance_size - header_size) >> kTaggedSizeLog2) - requested_embedder_fields"
        );
        check_le_3!(
            *instance_size as u32,
            JSObject::MAX_INSTANCE_SIZE as u32,
            c"static_cast<unsigned>(*instance_size) <= static_cast<unsigned>(JSObject::kMaxInstanceSize)"
        );
    }

    /// Unconditionally clear the type feedback vector, even those that we usually
    /// keep (e.g.: BinaryOp feedback).
    pub unsafe fn clear_all_type_feedback_info_for_testing(this: *mut Self, isolate: *mut Isolate) {
        Self::reset_if_code_flushed(
            this,
            isolate,
            &mut rt::scoped(optional_2::<function_106, OptionalMoveBaseFnFunction_20>::from_nullopt_t(NULLOPT)).0,
        );
        if Self::has_feedback_vector(this) {
            let vector = Self::feedback_vector(this);
            if FeedbackVector::clear_all_slots_for_testing(vector.arrow(), isolate) {
                IC::on_feedback_changed_isolate(
                    isolate,
                    vector,
                    FeedbackSlot::invalid(),
                    c"ClearAllTypeFeedbackInfoForTesting".as_ptr(),
                );
            }
        }
        // Also zero any embedded-feedback bytes inside the BytecodeArray so tests
        // that rely on %ClearFunctionFeedback observe a truly reset feedback state.
        if SharedFunctionInfo::has_bytecode_array(Self::shared(this).arrow()) {
            let bytecode_array = Handle::<BytecodeArray>::with_object(
                SharedFunctionInfo::get_bytecode_array_isolate(Self::shared(this).arrow(), isolate),
                isolate,
            );
            {
                rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, 0));
                while !BytecodeArrayIterator::done(it) {
                    'next: {
                        if !Bytecodes::is_embedded_feedback_bytecode(BytecodeArrayIterator::current_bytecode(it)) {
                            break 'next;
                        }
                        let operand_index: i32 = if Bytecodes::is_unary_op_with_embedded_feedback(
                            BytecodeArrayIterator::current_bytecode(it),
                        ) {
                            UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX
                        } else {
                            EMBEDDED_FEEDBACK_OPERAND_INDEX
                        };
                        BytecodeArray::set(
                            bytecode_array.arrow().arrow(),
                            BytecodeArrayIterator::get_embedded_feedback_offset(it, operand_index)
                                .wrapping_add(HEAP_OBJECT_TAG)
                                .wrapping_sub(BytecodeArray::HEADER_SIZE),
                            UNINITIALIZED_EMBEDDED_FEEDBACK as u8,
                        );
                    }
                    BytecodeArrayIterator::advance(it);
                }
            }
        }
        if SharedFunctionInfo::has_baseline_code(Self::shared(this).arrow()) {
            SharedFunctionInfo::flush_baseline_code(Self::shared(this).arrow());
        }
        if Self::active_tier_is_baseline(this, IsolateForSandbox::new::<Isolate>(isolate)) {
            Self::reset_tiering_requests(this, isolate);
            Self::update_code(
                this,
                isolate,
                Builtins::code_handle(Isolate::builtins(isolate), builtin::InterpreterEntryTrampoline).deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }
}
