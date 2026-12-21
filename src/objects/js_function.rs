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
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just, just_copy, nothing};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray};
use crate::lib::optional::{NULLOPT, OptionalDisableTemporaryObjectTracking, OptionalFnFunction_4, optional_2};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::flags::{Flags, bitand, bitand_4};
use crate::src::base::logging::{check, check_eq, check_eq_3, check_le, fatal, unreachable, v8_fatal};
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::{AllowAllocation, JSDispatchHandle, eq_2};
use crate::src::baseline::baseline::can_compile_with_baseline;
use crate::src::builtins::builtins::tiering_builtin;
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
use crate::src::copies::lib::optional::eq_value_code_kind;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::{
    Isolate, assign_return_on_exception_3, assign_return_on_exception_5, stack_check, throw_new_error,
};
use crate::src::execution::tiering_manager::TieringManager;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, Handle, Handle_2, direct_handle_tagged, handle, indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::ic::ic::IC;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::Bytecodes;
use crate::src::numbers::conversions::double_to_integer;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{CastTraitsImpl, cast, cast_ptr, trusted_cast, try_cast, try_cast_direct_handle};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::code_kind::{
    CodeKind, JS_FUNCTION_CODE_KINDS_MASK, OPTIMIZED_JS_FUNCTION_CODE_KINDS_MASK, code_kind_flag,
    code_kind_is_js_function, code_kind_is_optimized_js_function, code_kind_to_code_kind_flag, code_kind_to_string,
};
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::elements_kind::{ElementsKind, get_corresponding_rab_gsab_elements_kind};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackSlotKind, FeedbackVector};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::function_kind::{
    is_async_function, is_async_generator_function, is_class_constructor, is_derived_constructor,
    is_generator_function, is_resumable_function,
};
use crate::src::objects::heap_object::{
    CastTraitsMap, CastTraitsTuple2, HeapObject, is_accessor_info_heap_object, is_class_positions,
    is_closure_feedback_cell_array, is_context_heap_object, is_feedback_vector_heap_object,
    is_js_bound_function_heap_object, is_js_function_heap_object, is_js_receiver, is_js_receiver_heap_object,
    is_js_wrapped_function_heap_object, is_string, is_tuple2,
};
use crate::src::objects::hole::TheHole;
use crate::src::objects::instance_type::{InstanceType, is_js_function, is_js_function_without_prototype_map};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::{AccessorInfoHandling, JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState};
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{is_js_object_that_can_be_tracked_as_prototype_heap_object, is_number};
use crate::src::objects::objects::{
    CastTraitsJSFunction, EnforceDefineSemantics, Object, TransitionKindFlag, WriteBarrierMode, short_print,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_null, is_the_hole_tagged, is_undefined_object};
use crate::src::objects::property_details::{ABSENT, DONT_ENUM, READ_ONLY};
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::{ClassPositions, Tuple2};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion, TaggedUnionMapJSReceiver};
use crate::src::objects::tagged_field::{JSDispatchHandleMember, TaggedMember, TaggedMemberMap};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{JSAny, JSCallable, JSPrototype, Union, Union3, Union4, UnionStringSourceTextModule};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot, printf, printf_io_file};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::base::bits::is_power_of_two_i32};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionOrBoundFunctionOrWrappedFunction {
    pub base: JSObject,
}

rt::derives!(JSFunctionOrBoundFunctionOrWrappedFunction, base: JSObject);

impl JSFunctionOrBoundFunctionOrWrappedFunction {
    pub const LENGTH_DESCRIPTOR_INDEX: i32 = 0;

    pub const NAME_DESCRIPTOR_INDEX: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBoundFunction {
    pub base: JSFunctionOrBoundFunctionOrWrappedFunction,
    pub bound_target_function: TaggedMember<JSCallable>,
    pub bound_this: TaggedMember<UnionStringSourceTextModule>,
    pub bound_arguments: TaggedMember<FixedArray>,
}

rt::derives!(JSBoundFunction, base: JSFunctionOrBoundFunctionOrWrappedFunction);

impl JSBoundFunction {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWrappedFunction {
    pub base: JSFunctionOrBoundFunctionOrWrappedFunction,
    pub wrapped_target_function: TaggedMember<JSCallable>,
    pub context: TaggedMember<NativeContext>,
}

rt::derives!(JSWrappedFunction, base: JSFunctionOrBoundFunctionOrWrappedFunction);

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

rt::derives!(JSFunction, base: JSFunctionOrBoundFunctionOrWrappedFunction);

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

rt::derives!(JSFunctionWithoutPrototype, base: JSFunction);

impl JSFunctionWithoutPrototype {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    pub const MIN_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionWithPrototype {
    pub base: JSFunction,
    pub prototype_or_initial_map: TaggedMemberMap,
}

rt::derives!(JSFunctionWithPrototype, base: JSFunction);

impl JSFunctionWithPrototype {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    pub const MIN_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSClassConstructor {
    pub base: JSFunctionWithPrototype,
}

rt::derives!(JSClassConstructor, base: JSFunctionWithPrototype);

impl JSBoundFunction {
    // Include the non-inl header before the rest of the headers.

    // Include other inline headers *after* including js-function.h, such that e.g.
    // the definition of JSFunction is available (and this comment prevents
    // clang-format from merging that include into the following ones).

    // Has to be the last include (doesn't have include guards):

    /// JSBoundFunction accessors.
    #[inline]
    pub unsafe fn bound_target_function(&self) -> TaggedUnion<JSCallable> { self.bound_target_function.load_2() }

    #[inline]
    pub unsafe fn set_bound_target_function(&self, value: TaggedUnion<JSCallable>, mode: WriteBarrierMode) {
        self.bound_target_function.store_heap_object_ptr(self.base.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn bound_this(&self) -> TaggedUnion<UnionStringSourceTextModule, TaggedObject> {
        self.bound_this.load_3()
    }

    #[inline]
    pub unsafe fn set_bound_this(
        &self,
        value: TaggedUnion<UnionStringSourceTextModule, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        self.bound_this.store_heap_object_ptr_2(self.base.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn bound_arguments(&self) -> Tagged<FixedArray> {
        cast::<FixedArray, FixedArray, _, _>(self.bound_arguments.load())
    }

    #[inline]
    pub unsafe fn set_bound_arguments(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        self.bound_arguments.store(self.base.base.base.base.p(), value, mode);
    }
}

impl JSWrappedFunction {
    /// JSWrappedFunction accessors.
    #[inline]
    pub unsafe fn wrapped_target_function(&self) -> TaggedUnion<JSCallable> { self.wrapped_target_function.load_2() }

    #[inline]
    pub unsafe fn set_wrapped_target_function(&self, value: TaggedUnion<JSCallable>, mode: WriteBarrierMode) {
        self.wrapped_target_function.store_heap_object_ptr(self.base.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn set_context(&self, value: Tagged<NativeContext>, mode: WriteBarrierMode) {
        self.context.store(self.base.base.base.base.p(), value, mode);
    }
}

impl JSFunction {
    /// [raw_feedback_cell]: Gives raw access to the FeedbackCell used to hold the
    /// FeedbackVector eventually. Generally this shouldn't be used to get the
    /// feedback_vector, instead use feedback_vector() which correctly deals with
    /// the JSFunction's bytecode being flushed.
    #[inline]
    pub unsafe fn raw_feedback_cell(&self) -> Tagged<FeedbackCell> {
        cast::<FeedbackCell, FeedbackCell, _, _>(self.feedback_cell.load())
    }

    /// [raw_feedback_cell]: Gives raw access to the FeedbackCell used to hold the
    /// FeedbackVector eventually. Generally this shouldn't be used to get the
    /// feedback_vector, instead use feedback_vector() which correctly deals with
    /// the JSFunction's bytecode being flushed.
    #[inline]
    pub unsafe fn set_raw_feedback_cell(&self, value: Tagged<FeedbackCell>, mode: WriteBarrierMode) {
        self.feedback_cell.store(self.base.base.base.base.p(), value, mode);
    }

    /// [raw_feedback_cell] (synchronized version) When this is initialized from a
    /// newly allocated object (instead of a root sentinel), it should
    /// be written with release store semantics.
    #[inline]
    pub unsafe fn raw_feedback_cell_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> Tagged<FeedbackCell> {
        cast::<FeedbackCell, FeedbackCell, _, _>(self.feedback_cell.acquire_load::<Tagged<FeedbackCell>>())
    }

    /// [raw_feedback_cell] (synchronized version) When this is initialized from a
    /// newly allocated object (instead of a root sentinel), it should
    /// be written with release store semantics.
    #[inline]
    pub unsafe fn set_raw_feedback_cell_release_store_tag(
        &self,
        value: Tagged<FeedbackCell>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.feedback_cell.release_store(self.base.base.base.base.p(), value, mode);
    }

    /// Functions related to feedback vector. feedback_vector() can be used once
    /// the function has feedback vectors allocated. feedback vectors may not be
    /// available after compile when lazily allocating feedback vectors.
    #[inline]
    // DCHECK(has_feedback_vector());
    pub unsafe fn feedback_vector(&self) -> Tagged<FeedbackVector> {
        cast::<FeedbackVector, Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>, _, _>(
            self.raw_feedback_cell().value(),
        )
    }

    #[inline]
    // DCHECK(has_closure_feedback_cell_array());
    pub unsafe fn closure_feedback_cell_array(&self) -> Tagged<ClosureFeedbackCellArray> {
        cast::<ClosureFeedbackCellArray, Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>, _, _>(
            self.raw_feedback_cell().value(),
        )
    }

    /// Completes inobject slack tracking on initial map if it is active.
    #[inline]
    pub unsafe fn complete_inobject_slack_tracking_if_active(&self, isolate: Ptr<Isolate>) {
        if !self.has_prototype_slot() {
            return;
        }
        let mut initial_map = <Tagged<Map>>::new();
        if self.try_get_initial_map(initial_map.p()) && initial_map.is_inobject_slack_tracking_in_progress() {
            MapUpdater::complete_inobject_slack_tracking(isolate, initial_map);
        }
    }

    /// Get the abstract code associated with the function, which will either be
    /// an InstructionStream object or a BytecodeArray.
    #[inline]
    pub unsafe fn abstract_code(&self, isolate: Ptr<Isolate>) -> Tagged<AbstractCode> {
        if self.active_tier_is_ignition(IsolateForSandbox::from_isolate(isolate)) {
            cast::<AbstractCode, BytecodeArray, _, Tagged<AbstractCode>>(
                self.shared().get_bytecode_array_isolate(isolate),
            )
        } else {
            cast::<AbstractCode, Code, _, Tagged<AbstractCode>>(
                self.code_with_tag(IsolateForSandbox::from_isolate(isolate), ACQUIRE_LOAD),
            )
        }
    }

    #[inline]
    pub unsafe fn length(&self) -> u32 { self.shared().length() as u32 }

    #[inline]
    pub unsafe fn update_optimized_code(&self, isolate: Ptr<Isolate>, code: Tagged<Code>, mode: WriteBarrierMode) {
        // DCHECK(code->is_optimized_code());
        if code.is_context_specialized() {
            // We can only set context-specialized code for single-closure cells.
            if self.raw_feedback_cell().map().base.base.ne(ReadOnlyRoots::from_isolate(isolate)
                .one_closure_cell_map()
                .base
                .base
                .base)
            {
                return;
            }
        }
        self.update_code_impl(isolate, code, mode, false);
    }

    #[inline]
    pub unsafe fn update_code_impl(
        &self,
        isolate: Ptr<Isolate>,
        value: Tagged<Code>,
        mode: WriteBarrierMode,
        keep_tiering_request: bool,
    ) {
        let mut handle = self.dispatch_handle();
        if eq_2(handle, NULL_JS_DISPATCH_HANDLE) {
            handle = self.raw_feedback_cell().dispatch_handle();
            // DCHECK_NE(handle, NULL_JS_DISPATCH_HANDLE);
            self.set_dispatch_handle(handle, mode);
        }
        if value.is_optimized_code() {
            // Required for being able to deoptimize this code.
            // DCHECK_EQ(value->js_dispatch_handle(), NULL_JS_DISPATCH_HANDLE);
            value.set_js_dispatch_handle(handle);
        }
        if keep_tiering_request {
            isolate.js_dispatch_table().set_code_keep_tiering_request(
                handle,
                value,
                TaggedHeapObject::from_heap_object(self.base.base.base.base.p()),
                isolate,
                mode,
            );
        } else {
            isolate.js_dispatch_table().set_code(
                handle,
                value,
                TaggedHeapObject::from_heap_object(self.base.base.base.base.p()),
                isolate,
                mode,
            );
        }
        if V8_FLAGS.log_function_events.to_value() {
            isolate.js_dispatch_table().set_tiering_request(
                handle,
                tiering_builtin::FUNCTION_LOG_NEXT_EXECUTION,
                isolate,
            );
        }
    }

    #[inline]
    pub unsafe fn update_code(&self, isolate: Ptr<Isolate>, code: Tagged<Code>, mode: WriteBarrierMode) {
        // Optimized code must go through UpdateOptimized code, which sets a
        // back-reference in the code object to the dispatch handle for
        // deoptimization.
        check!(!code.is_optimized_code(), c"!code->is_optimized_code()");
        self.update_code_impl(isolate, code, mode, false);
    }

    #[inline]
    pub unsafe fn update_code_keep_tiering_requests(
        &self,
        isolate: Ptr<Isolate>,
        code: Tagged<Code>,
        mode: WriteBarrierMode,
    ) {
        check!(!code.is_optimized_code(), c"!code->is_optimized_code()");
        self.update_code_impl(isolate, code, mode, true);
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
    pub unsafe fn code(&self, isolate: IsolateForSandbox) -> Tagged<Code> {
        Isolate::Current().js_dispatch_table().get_code(self.dispatch_handle())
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
    pub unsafe fn code_with_tag(&self, isolate: IsolateForSandbox, tag: AcquireLoadTag) -> Tagged<Code> {
        Isolate::Current().js_dispatch_table().get_code(self.dispatch_handle_with_acquire_load_tag(tag))
    }

    /// Returns the raw content of the Code field. When reading from a background
    /// thread, the code field may still be uninitialized, in which case the field
    /// contains Smi::zero().
    #[inline]
    pub unsafe fn raw_code(&self, isolate: IsolateForSandbox) -> TaggedUnion<Union<Smi, Code>, TaggedObject> {
        let handle = self.dispatch_handle();
        if eq_2(handle, NULL_JS_DISPATCH_HANDLE) {
            return TaggedUnion::from_tagged_smi(Smi::zero());
        }
        TaggedUnion::from_tagged(Isolate::Current().js_dispatch_table().get_code(handle))
    }

    #[inline]
    pub unsafe fn raw_code_with_tag(
        &self,
        isolate: IsolateForSandbox,
        tag: AcquireLoadTag,
    ) -> TaggedUnion<Union<Smi, Code>, TaggedObject> {
        let handle = self.dispatch_handle_with_acquire_load_tag(tag);
        if eq_2(handle, NULL_JS_DISPATCH_HANDLE) {
            return TaggedUnion::from_tagged_smi(Smi::zero());
        }
        TaggedUnion::from_tagged(Isolate::Current().js_dispatch_table().get_code(handle))
    }

    #[inline]
    pub unsafe fn allocate_dispatch_handle(
        function: DirectHandle<Self>,
        isolate: Ptr<Isolate>,
        parameter_count: u16,
        code: DirectHandle<Code>,
        mode: WriteBarrierMode,
    ) -> JSDispatchHandle {
        // DCHECK_EQ(function->raw_feedback_cell()->dispatch_handle(), NULL_JS_DISPATCH_HANDLE);
        HeapObject::allocate_and_install_js_dispatch_handle(
            function,
            offset_of!(Self, dispatch_handle),
            isolate,
            parameter_count,
            code,
            mode,
        )
    }

    #[inline]
    pub unsafe fn clear_dispatch_handle(&self) { self.dispatch_handle.relaxed_clear(); }

    #[inline]
    pub unsafe fn set_dispatch_handle(&self, handle: JSDispatchHandle, mode: WriteBarrierMode) {
        self.dispatch_handle.release_store(self.base.base.base.base.p(), handle, mode);
    }

    #[inline]
    pub unsafe fn dispatch_handle(&self) -> JSDispatchHandle { self.dispatch_handle.relaxed_load() }

    #[inline]
    pub unsafe fn dispatch_handle_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> JSDispatchHandle {
        self.dispatch_handle.acquire_load()
    }

    #[inline]
    pub unsafe fn context_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> Tagged<Context> {
        cast::<Context, Context, _, _>(self.context.acquire_load::<Tagged<Context>>())
    }

    #[inline]
    pub unsafe fn set_context_release_store_tag(
        &self,
        value: Tagged<Context>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.context.release_store(self.base.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn set_context(&self, value: Tagged<Context>, mode: WriteBarrierMode) {
        self.context.store(self.base.base.base.base.p(), value, mode);
    }

    /// [shared]: The information about the function that can be shared by
    /// instances.
    /// TODO(ishell): Why relaxed read but release store?
    #[inline]
    pub unsafe fn shared(&self) -> Tagged<SharedFunctionInfo> {
        cast::<SharedFunctionInfo, SharedFunctionInfo, _, _>(
            self.shared_function_info.relaxed_load::<Tagged<SharedFunctionInfo>>(),
        )
    }

    #[inline]
    pub unsafe fn shared_with_relaxed_load_tag(&self, p1: RelaxedLoadTag) -> Tagged<SharedFunctionInfo> {
        cast::<SharedFunctionInfo, SharedFunctionInfo, _, _>(
            self.shared_function_info.relaxed_load::<Tagged<SharedFunctionInfo>>(),
        )
    }

    /// [shared]: The information about the function that can be shared by
    /// instances.
    #[inline]
    pub unsafe fn set_shared(&self, value: Tagged<SharedFunctionInfo>, mode: WriteBarrierMode) {
        // Release semantics to support acquire read in needs_reset_due_to_flushed_bytecode
        self.shared_function_info.release_store(self.base.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn tiering_in_progress(&self) -> bool {
        if !self.has_feedback_vector() {
            return false;
        }
        self.feedback_vector().tiering_in_progress()
    }

    /// NB: Tiering includes Optimization and Logging requests.
    #[inline]
    pub unsafe fn is_tiering_requested_or_in_progress(&self, isolate: Ptr<Isolate>) -> bool {
        if !self.has_feedback_vector() {
            return false;
        }
        self.tiering_in_progress() || isolate.js_dispatch_table().is_tiering_requested(self.dispatch_handle())
    }

    #[inline]
    pub unsafe fn is_maglev_requested(&self, isolate: Ptr<Isolate>) -> bool {
        let jdt = isolate.js_dispatch_table();
        let entrypoint = jdt.get_entrypoint(self.dispatch_handle());
        let embedded_data = EmbeddedData::from_blob_with_isolate(isolate);
        if entrypoint == embedded_data.instruction_start_of(builtin::StartMaglevOptimizeJob) {
            rt::dcheck!(jdt.is_tiering_requested_with_builtin(
                self.dispatch_handle(),
                tiering_builtin::START_MAGLEV_OPTIMIZE_JOB,
                isolate
            ));
            return tiering_builtin::START_MAGLEV_OPTIMIZE_JOB != tiering_builtin::FUNCTION_LOG_NEXT_EXECUTION;
        }
        if entrypoint == embedded_data.instruction_start_of(builtin::OptimizeMaglevEager) {
            rt::dcheck!(jdt.is_tiering_requested_with_builtin(
                self.dispatch_handle(),
                tiering_builtin::OPTIMIZE_MAGLEV_EAGER,
                isolate
            ));
            return tiering_builtin::OPTIMIZE_MAGLEV_EAGER != tiering_builtin::FUNCTION_LOG_NEXT_EXECUTION;
        }
        false
    }

    #[inline]
    pub unsafe fn is_turbofan_requested(&self, isolate: Ptr<Isolate>) -> bool {
        let jdt = isolate.js_dispatch_table();
        let entrypoint = jdt.get_entrypoint(self.dispatch_handle());
        let embedded_data = EmbeddedData::from_blob_with_isolate(isolate);
        if entrypoint == embedded_data.instruction_start_of(builtin::StartTurbofanOptimizeJob) {
            rt::dcheck!(jdt.is_tiering_requested_with_builtin(
                self.dispatch_handle(),
                tiering_builtin::START_TURBOFAN_OPTIMIZE_JOB,
                isolate
            ));
            return tiering_builtin::START_TURBOFAN_OPTIMIZE_JOB != tiering_builtin::FUNCTION_LOG_NEXT_EXECUTION;
        }
        if entrypoint == embedded_data.instruction_start_of(builtin::OptimizeTurbofanEager) {
            rt::dcheck!(jdt.is_tiering_requested_with_builtin(
                self.dispatch_handle(),
                tiering_builtin::OPTIMIZE_TURBOFAN_EAGER,
                isolate
            ));
            return tiering_builtin::OPTIMIZE_TURBOFAN_EAGER != tiering_builtin::FUNCTION_LOG_NEXT_EXECUTION;
        }
        false
    }

    #[inline]
    pub unsafe fn is_optimization_requested(&self, isolate: Ptr<Isolate>) -> bool {
        self.is_maglev_requested(isolate) || self.is_turbofan_requested(isolate)
    }

    #[inline(always)]
    pub unsafe fn get_requested_optimization_if_any(
        &self,
        isolate: Ptr<Isolate>,
        mode: ConcurrencyMode,
    ) -> optional_2<CodeKind> {
        let jdt = isolate.js_dispatch_table();
        let entrypoint = jdt.get_entrypoint(self.dispatch_handle());
        let embedded_data = EmbeddedData::from_blob_with_isolate(isolate);
        let builtin: optional_2<i32> = 'at_once: {
            if entrypoint == embedded_data.instruction_start_of(builtin::StartMaglevOptimizeJob) {
                rt::dcheck!(jdt.is_tiering_requested_with_builtin(
                    self.dispatch_handle(),
                    tiering_builtin::START_MAGLEV_OPTIMIZE_JOB,
                    isolate
                ));
                break 'at_once optional_2::from_value(tiering_builtin::START_MAGLEV_OPTIMIZE_JOB);
            }
            if entrypoint == embedded_data.instruction_start_of(builtin::OptimizeMaglevEager) {
                rt::dcheck!(jdt.is_tiering_requested_with_builtin(
                    self.dispatch_handle(),
                    tiering_builtin::OPTIMIZE_MAGLEV_EAGER,
                    isolate
                ));
                break 'at_once optional_2::from_value(tiering_builtin::OPTIMIZE_MAGLEV_EAGER);
            }
            if entrypoint == embedded_data.instruction_start_of(builtin::StartTurbofanOptimizeJob) {
                rt::dcheck!(jdt.is_tiering_requested_with_builtin(
                    self.dispatch_handle(),
                    tiering_builtin::START_TURBOFAN_OPTIMIZE_JOB,
                    isolate
                ));
                break 'at_once optional_2::from_value(tiering_builtin::START_TURBOFAN_OPTIMIZE_JOB);
            }
            if entrypoint == embedded_data.instruction_start_of(builtin::OptimizeTurbofanEager) {
                rt::dcheck!(jdt.is_tiering_requested_with_builtin(
                    self.dispatch_handle(),
                    tiering_builtin::OPTIMIZE_TURBOFAN_EAGER,
                    isolate
                ));
                break 'at_once optional_2::from_value(tiering_builtin::OPTIMIZE_TURBOFAN_EAGER);
            }
            if entrypoint == embedded_data.instruction_start_of(builtin::FunctionLogNextExecution) {
                rt::dcheck!(jdt.is_tiering_requested_with_builtin(
                    self.dispatch_handle(),
                    tiering_builtin::FUNCTION_LOG_NEXT_EXECUTION,
                    isolate
                ));
                break 'at_once optional_2::from_value(tiering_builtin::FUNCTION_LOG_NEXT_EXECUTION);
            }
            if entrypoint == embedded_data.instruction_start_of(builtin::MarkReoptimizeLazyDeoptimized) {
                rt::dcheck!(jdt.is_tiering_requested_with_builtin(
                    self.dispatch_handle(),
                    tiering_builtin::MARK_REOPTIMIZE_LAZY_DEOPTIMIZED,
                    isolate
                ));
                break 'at_once optional_2::from_value(tiering_builtin::MARK_REOPTIMIZE_LAZY_DEOPTIMIZED);
            }
            if entrypoint == embedded_data.instruction_start_of(builtin::MarkLazyDeoptimized) {
                rt::dcheck!(jdt.is_tiering_requested_with_builtin(
                    self.dispatch_handle(),
                    tiering_builtin::MARK_LAZY_DEOPTIMIZED,
                    isolate
                ));
                break 'at_once optional_2::from_value(tiering_builtin::MARK_LAZY_DEOPTIMIZED);
            }
            if entrypoint == embedded_data.instruction_start_of(builtin::MarkFlushed) {
                rt::dcheck!(jdt.is_tiering_requested_with_builtin(
                    self.dispatch_handle(),
                    tiering_builtin::MARK_FLUSHED,
                    isolate
                ));
                break 'at_once optional_2::from_value(tiering_builtin::MARK_FLUSHED);
            }
            rt::dcheck!(!jdt.is_tiering_requested(self.dispatch_handle()));
            optional_2::<i32>::new()
        };
        if !builtin.to_bool() {
            return optional_2::new();
        }
        match *builtin.deref_mut() {
            tiering_builtin::OPTIMIZE_MAGLEV_EAGER => {
                if matches!(mode, ConcurrencyMode::Synchronous) {
                    return optional_2::from_value(CodeKind::MAGLEV);
                }
            }
            tiering_builtin::START_MAGLEV_OPTIMIZE_JOB => {
                if matches!(mode, ConcurrencyMode::Concurrent) {
                    return optional_2::from_value(CodeKind::MAGLEV);
                }
            }
            tiering_builtin::OPTIMIZE_TURBOFAN_EAGER => {
                if matches!(mode, ConcurrencyMode::Synchronous) {
                    return optional_2::from_value(CodeKind::TURBOFAN_JS);
                }
            }
            tiering_builtin::START_TURBOFAN_OPTIMIZE_JOB => {
                if matches!(mode, ConcurrencyMode::Concurrent) {
                    return optional_2::from_value(CodeKind::TURBOFAN_JS);
                }
            }
            tiering_builtin::MARK_LAZY_DEOPTIMIZED
            | tiering_builtin::MARK_REOPTIMIZE_LAZY_DEOPTIMIZED
            | tiering_builtin::MARK_FLUSHED
            | tiering_builtin::FUNCTION_LOG_NEXT_EXECUTION => {}
            _ => {}
        }
        optional_2::new()
    }

    #[inline]
    pub unsafe fn reset_tiering_requests(&self, isolate: Ptr<Isolate>) {
        if self.has_feedback_vector() {
            self.feedback_vector().reset_osr_urgency();
        }
        isolate.js_dispatch_table().reset_tiering_request(self.dispatch_handle());
    }

    #[inline]
    pub unsafe fn set_tiering_in_progress(&self, isolate: Ptr<Isolate>, in_progress: bool, osr_offset: BytecodeOffset) {
        if !self.has_feedback_vector() {
            return;
        }
        if osr_offset.is_none() {
            self.feedback_vector().set_tiering_in_progress(in_progress);
            self.set_interrupt_budget(isolate, BudgetModification::Reset, optional_2::new());
        } else {
            self.feedback_vector().set_osr_tiering_in_progress(in_progress);
        }
    }

    #[inline]
    // DCHECK(has_feedback_vector());
    pub unsafe fn osr_tiering_in_progress(&self) -> bool { self.feedback_vector().osr_tiering_in_progress() }

    #[inline]
    pub unsafe fn has_feedback_vector(&self) -> bool {
        self.shared().is_compiled() && is_feedback_vector_heap_object(self.raw_feedback_cell().value().base)
    }

    /// Functions related to closure feedback cell array that holds feedback cells
    /// used to create closures from this function. We allocate closure feedback
    /// cell arrays after compile, when we want to allocate feedback vectors
    /// lazily.
    #[inline]
    pub unsafe fn has_closure_feedback_cell_array(&self) -> bool {
        self.shared().is_compiled() && is_closure_feedback_cell_array(self.raw_feedback_cell().value().base)
    }

    /// [context]: The context for this function.
    #[inline]
    pub unsafe fn context(&self) -> Tagged<Context> { cast::<Context, Context, _, _>(self.context.load()) }

    #[inline]
    pub unsafe fn has_context(&self) -> bool { is_context_heap_object(self.context.load().base) }

    #[inline]
    pub unsafe fn global_proxy(&self) -> Tagged<JSGlobalProxy> { self.context().global_proxy() }

    #[inline]
    pub unsafe fn native_context(&self) -> Tagged<NativeContext> { self.context().native_context() }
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
    pub unsafe fn prototype_or_initial_map(&self, p1: AcquireLoadTag) -> TaggedUnionMapJSReceiver {
        cast::<Union4<JSReceiver, Map, Tuple2, TheHole>, Union4<JSReceiver, Map, Tuple2, TheHole>, _, _>(
            self.prototype_or_initial_map.acquire_load::<TaggedUnionMapJSReceiver>(),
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
        &self,
        value: TaggedUnionMapJSReceiver,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.prototype_or_initial_map.release_store(self.base.base.base.base.base.p(), value, mode);
    }
}

impl JSFunction {
    #[inline]
    // DCHECK(has_prototype_slot());
    pub unsafe fn prototype_or_initial_map(&self, tag: AcquireLoadTag) -> TaggedUnionMapJSReceiver {
        cast_ptr::<JSFunctionWithPrototype, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug())
            .prototype_or_initial_map(tag)
    }

    #[inline]
    pub unsafe fn set_prototype_or_initial_map(
        &self,
        value: TaggedUnionMapJSReceiver,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        rt::dcheck!(self.has_prototype_slot());
        cast_ptr::<JSFunctionWithPrototype, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug())
            .set_prototype_or_initial_map(value, tag, mode);
    }

    #[inline]
    pub unsafe fn has_prototype_slot(&self) -> bool {
        // It's slightly cheaper to check for JSFunctionWithoutPrototype because
        // there's only one such instance type.
        !is_js_function_without_prototype_map(self.map())
    }
}

/// This struct is defined outside of JSFunction class because the V8_OBJECT
/// macro enables "-Wpadded" warning (requirement for explicit padding) which
/// we don't need for this struct.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeOrInitialMapData {
    pub instance_prototype: TaggedUnion<JSPrototype>,
    pub non_instance_prototype_tuple: Tagged<Tuple2>,
    pub non_instance_prototype: TaggedUnion<JSAny, TaggedObject>,
    pub initial_map: Tagged<Map>,
    pub has_instance_prototype: bool,
    pub has_non_instance_prototype: bool,
    pub has_initial_map: bool,
}

impl PrototypeOrInitialMapData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            instance_prototype: TaggedUnion::new(),
            non_instance_prototype_tuple: Tagged::new(),
            non_instance_prototype: TaggedUnion::new(),
            initial_map: Tagged::new(),
            has_instance_prototype: false,
            has_non_instance_prototype: false,
            has_initial_map: false,
        }
    }
}

impl JSFunction {
    #[inline]
    pub unsafe fn try_get_prototype_or_initial_map(&self, out: Ptr<PrototypeOrInitialMapData>) -> bool {
        rt::dcheck!(self.has_prototype_slot());
        let mut proto_or_map = self.prototype_or_initial_map(ACQUIRE_LOAD).base;
        if is_the_hole_tagged(proto_or_map) {
            return false;
        }
        out.m().has_instance_prototype = false;
        out.m().has_non_instance_prototype = false;
        out.m().has_initial_map = false;
        let mut tuple = <Tagged<Tuple2>>::new();
        if try_cast::<
            Tuple2,
            HeapObject,
            _,
            _,
            CastTraitsImpl<Tuple2>,
            CastTraitsTuple2,
            (),
            _,
            CastTraitsTuple2,
            (),
            _,
            _,
            _,
            _,
        >(proto_or_map, tuple.p())
        {
            out.m().non_instance_prototype_tuple = tuple;
            out.m().has_non_instance_prototype = true;
            out.m().non_instance_prototype = cast::<JSAny, Object, _, TaggedUnion<JSAny, TaggedObject>>(tuple.value2());
            proto_or_map = cast::<HeapObject, Object, _, TaggedHeapObject>(tuple.value1());
        }
        let mut initial_map = <Tagged<Map>>::new();
        if try_cast::<Map, HeapObject, _, _, CastTraitsImpl<Map>, CastTraitsMap, (), _, CastTraitsMap, (), _, _, _, _>(
            proto_or_map,
            initial_map.p(),
        ) {
            out.m().instance_prototype = initial_map.prototype();
            out.m().has_initial_map = true;
            out.m().initial_map = initial_map;
            out.m().has_instance_prototype = !is_null(out.instance_prototype.base);
            rt::dcheck!(!!out.has_instance_prototype || Isolate::Current().bootstrapper().is_active());
            return true;
        }
        rt::dcheck!(is_js_receiver_heap_object(proto_or_map));
        out.m().has_instance_prototype = true;
        out.instance_prototype
            .assign::<JSReceiver, _>(cast::<JSReceiver, HeapObject, _, Tagged<JSReceiver>>(proto_or_map));
        true
    }

    #[inline]
    pub unsafe fn try_get_initial_map(&self, out_initial_map: Ptr<Tagged<Map>>) -> bool {
        let mut pomd = PrototypeOrInitialMapData::new();
        if !self.try_get_prototype_or_initial_map(pomd.p()) {
            return false;
        }
        if pomd.has_initial_map {
            *out_initial_map.m() = pomd.initial_map;
            return true;
        }
        false
    }

    /// The initial map for an object created by this constructor.
    #[inline]
    pub unsafe fn initial_map(&self) -> Tagged<Map> {
        rt::dcheck!(self.has_prototype_slot());
        let mut initial_map = <Tagged<Map>>::new();
        self.try_get_initial_map(initial_map.p());
        // DCHECK(succeeded);
        initial_map
    }

    #[inline]
    pub unsafe fn has_initial_map(&self) -> bool {
        rt::dcheck!(self.has_prototype_slot());
        let mut initial_map = <Tagged<Map>>::new();
        self.try_get_initial_map(initial_map.p())
    }

    /// Returns true if the function has an initialized instance prototype value
    /// (the prototype that will be set as __proto__ for instances created by this
    /// function).
    #[inline]
    pub unsafe fn has_instance_prototype(&self) -> bool {
        rt::dcheck!(self.has_prototype_slot());
        let mut pomd = PrototypeOrInitialMapData::new();
        if !self.try_get_prototype_or_initial_map(pomd.p()) {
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
    pub unsafe fn has_prototype(&self) -> bool {
        rt::dcheck!(self.has_prototype_slot());
        let mut pomd = PrototypeOrInitialMapData::new();
        self.try_get_prototype_or_initial_map(pomd.p())
    }

    /// Returns true if this function's kind guarantees that it has a
    /// non-configurable "prototype" property.
    #[inline]
    pub unsafe fn has_prototype_property(&self) -> bool {
        (self.has_prototype_slot() && self.map().is_constructor()) || is_generator_function(self.shared().kind())
    }

    /// Returns true if accessing function's "prototype" property requires a
    /// property lookup (i.e. the function kind does not guarantee that it has
    /// a non-configurable "prototype" property).
    #[inline]
    pub unsafe fn prototype_requires_runtime_lookup(&self) -> bool {
        if !self.has_prototype_property() {
            return true;
        }
        let proto_or_map = TaggedObject::from_tagged_impl(self.prototype_or_initial_map(ACQUIRE_LOAD).base.base);
        is_tuple2(proto_or_map)
    }

    /// Returns instance prototype object based on function's kind which should
    /// be used when function is in non-instance prototype mode.
    /// See https://tc39.es/ecma262/#sec-ordinarycreatefromconstructor and
    /// https://tc39.es/ecma262/#sec-getprototypefromconstructor.
    #[inline]
    pub unsafe fn get_intrinsic_default_proto(&self) -> Tagged<JSReceiver> {
        let kind = self.shared().kind();
        let native_context = self.context_with_acquire_load_tag(ACQUIRE_LOAD).native_context();
        <Tagged<JSReceiver>>::from_tagged::<JSObject>(if is_generator_function(kind) {
            if is_async_function(kind) {
                native_context.initial_async_generator_prototype()
            } else {
                native_context.initial_generator_prototype()
            }
        } else {
            native_context.initial_object_prototype()
        })
    }

    #[inline]
    pub unsafe fn instance_prototype(&self) -> Tagged<JSReceiver> {
        rt::dcheck!(self.has_instance_prototype());
        let mut pomd = PrototypeOrInitialMapData::new();
        self.try_get_prototype_or_initial_map(pomd.p());
        // DCHECK(succeeded);
        // By the time of this query, the instance prototype must already be fully
        // set (initial map's prototype might be temporarily set to Null during
        // bootstrapping and creation of builtins prototypes).
        rt::dcheck!(is_js_receiver_heap_object(pomd.instance_prototype.base));
        cast::<JSReceiver, JSPrototype, _, _>(pomd.instance_prototype)
    }

    #[inline]
    pub unsafe fn prototype(&self) -> TaggedUnion<JSAny, TaggedObject> {
        rt::dcheck!(self.has_prototype());
        let mut pomd = PrototypeOrInitialMapData::new();
        self.try_get_prototype_or_initial_map(pomd.p());
        // DCHECK(succeeded);
        if pomd.has_non_instance_prototype {
            return pomd.non_instance_prototype;
        }
        TaggedUnion::from_tagged_union(pomd.instance_prototype)
    }

    /// Returns if this function has been compiled to native code yet.
    #[inline]
    pub unsafe fn is_compiled(&self, isolate: IsolateForSandbox) -> bool {
        !eq_2(self.dispatch_handle_with_acquire_load_tag(ACQUIRE_LOAD), NULL_JS_DISPATCH_HANDLE)
            && self.code_with_tag(isolate, ACQUIRE_LOAD).builtin_id() != builtin::CompileLazy
            && self.shared().is_compiled()
    }

    /// Resets function to clear compiled data after bytecode has been flushed.
    #[inline]
    pub unsafe fn needs_reset_due_to_flushed_bytecode(&self, isolate: Ptr<Isolate>) -> bool {
        // The function is only used sequentially. Concurrent cases need to take care
        // of loading the fields themselves.
        let sfi = cast::<SharedFunctionInfo, SharedFunctionInfo, _, Tagged<SharedFunctionInfo>>(self.shared());
        let code = trusted_cast::<Code, Union<Smi, Code>, _, Tagged<Code>>(
            self.raw_code(IsolateForSandbox::from_isolate(isolate)),
        );
        self.needs_reset_due_to_flushed_bytecode_with_sfi(isolate, sfi, code)
    }

    #[inline]
    pub unsafe fn needs_reset_due_to_flushed_bytecode_with_sfi(
        &self,
        isolate: Ptr<Isolate>,
        sfi: Tagged<SharedFunctionInfo>,
        code: Tagged<Code>,
    ) -> bool {
        // With leaptiering we can have compile_lazy as the code object but
        // still an optimization trampoline installed.
        !sfi.is_compiled() && (code.builtin_id() != builtin::CompileLazy || self.is_optimization_requested(isolate))
    }

    /// Returns if the closure's code field has to be updated because it has
    /// stale baseline code.
    #[inline]
    pub unsafe fn needs_reset_due_to_flushed_baseline_code(&self, isolate: IsolateForSandbox) -> bool {
        matches!(self.code(isolate).kind(), CodeKind::BASELINE) && !self.shared().has_baseline_code()
    }

    #[inline]
    pub unsafe fn reset_if_code_flushed(
        &self,
        isolate: Ptr<Isolate>,
        gc_notify_updated_slot: Ptr<OptionalFnFunction_4>,
    ) {
        let bytecode_can_flush = V8_FLAGS.flush_bytecode.to_value() || V8_FLAGS.stress_snapshot.to_value();
        let baseline_code_can_flush = V8_FLAGS.flush_baseline_code.to_value() || V8_FLAGS.stress_snapshot.to_value();
        if !bytecode_can_flush && !baseline_code_can_flush {
            return;
        }
        rt::dcheck!(!self.needs_reset_due_to_flushed_bytecode(isolate) || bytecode_can_flush);
        if bytecode_can_flush && self.needs_reset_due_to_flushed_bytecode(isolate) {
            // Bytecode was flushed and function is now uncompiled, reset JSFunction
            // by setting code to compile_lazy and clearing the feedback vector.
            self.reset_tiering_requests(isolate);
            self.update_code(
                isolate,
                isolate.builtins().code_handle(builtin::CompileLazy).deref(),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
            {
                rt::temp!(t, OptionalFnFunction_4);
                self.raw_feedback_cell().reset_feedback_vector({
                    t.p().construct_copy_optional(gc_notify_updated_slot);
                    t.live()
                });
            }
            return;
        }
        rt::dcheck!(
            !self.needs_reset_due_to_flushed_baseline_code(IsolateForSandbox::from_isolate(isolate))
                || baseline_code_can_flush
        );
        if baseline_code_can_flush
            && self.needs_reset_due_to_flushed_baseline_code(IsolateForSandbox::from_isolate(isolate))
        {
            // Flush baseline code from the closure if required
            self.reset_tiering_requests(isolate);
            self.update_code(
                isolate,
                isolate.builtins().code_handle(builtin::InterpreterEntryTrampoline).deref(),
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
    pub unsafe fn get_attached_code_kinds(&self, isolate: IsolateForSandbox) -> Flags<i32, i32, i32> {
        let kind = self.code(isolate).kind();
        if !code_kind_is_js_function(kind) {
            return Flags::<i32, i32, i32>::new();
        }
        if code_kind_is_optimized_js_function(kind) && self.code(isolate).marked_for_deoptimization() {
            return Flags::<i32, i32, i32>::new();
        }
        Flags::from_flag(code_kind_to_code_kind_flag(kind))
    }

    /// Returns the set of code kinds of compilation artifacts (bytecode,
    /// generated code) attached to this JSFunction.
    /// Note that attached code objects that are marked_for_deoptimization are not
    /// included in this set.
    /// Also considers locations outside of this JSFunction. For example the
    /// optimized code cache slot in the feedback vector, and the shared function
    /// info.
    pub unsafe fn get_available_code_kinds(&self, isolate: IsolateForSandbox) -> Flags<i32, i32, i32> {
        let result = self.get_attached_code_kinds(isolate);
        if bitand_4(result, code_kind_flag::INTERPRETED_FUNCTION).to_mask_type() == 0 {
            // The SharedFunctionInfo could have attached bytecode.
            if self.shared().has_bytecode_array() {
                result.bitor_assign(code_kind_flag::INTERPRETED_FUNCTION);
            }
        }
        if bitand_4(result, code_kind_flag::BASELINE).to_mask_type() == 0 {
            // The SharedFunctionInfo could have attached baseline code.
            if self.shared().has_baseline_code() {
                result.bitor_assign(code_kind_flag::BASELINE);
            }
        }
        // DCHECK_EQ((result & ~JS_FUNCTION_CODE_KINDS_MASK), 0);
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn trace_optimization_status(&self, format: Ptr<i8>, va_: rt::Varargs) {
        if !V8_FLAGS.trace_opt_status.to_value() {
            return;
        }
        let isolate = Isolate::Current();
        printf(c"[optimization status (".p(), rt::va!());
        {
            let mut arguments = rt::room!([__va_list_tag; 1]);
            rt::va_start(arguments.p().cast::<rt::VaList>(), va_);
            OS::v_print(format, arguments.p().cast());
        }
        printf(c")".p(), rt::va!());
        if rt::strlen(rt::scoped(self.debug_name_c_str()).0.get()) == 0 {
            printf(c" (anonymous %p)".p(), rt::va!(Ptr::new(self.ptr() as *mut rt::c_void)));
        } else {
            printf(c" %s".p(), rt::va!(rt::scoped(self.debug_name_c_str()).0.get()));
        }
        if !self.has_feedback_vector() {
            printf(c" !feedback]\n".p(), rt::va!());
            return;
        }
        printf(
            c" %s".p(),
            rt::va!(code_kind_to_string(
                *Ptr::to(&mut self.get_active_tier(IsolateForSandbox::from_isolate(isolate))).value_move()
            )),
        );
        if self.is_maglev_requested(isolate) {
            printf(c" ^M".p(), rt::va!());
        } else if self.is_turbofan_requested(isolate) {
            printf(c" ^TF".p(), rt::va!());
        }
        let feedback = self.feedback_vector();
        let metadata = feedback.metadata();
        let mut i: i32 = 0;
        while i < metadata.slot_count() {
            let slot = FeedbackSlot::with_id(i);
            if matches!(metadata.get_kind(slot), FeedbackSlotKind::JumpLoop) {
                let value = feedback.get(slot);
                if value.is_cleared_weak() {
                    printf(c" .".p(), rt::va!());
                } else {
                    let code = cast::<CodeWrapper, HeapObject, _, Tagged<CodeWrapper>>(
                        value.get_heap_object_assume_weak_weak(),
                    )
                    .code(IsolateForSandbox::from_isolate(isolate));
                    printf(c" %i:".p(), rt::va!(code.osr_offset().to_int()));
                    if matches!(code.kind(), CodeKind::MAGLEV) {
                        printf(c"m".p(), rt::va!());
                    } else {
                        // DCHECK_EQ(CodeKind::TURBOFAN_JS, code->kind());
                        printf(c"t".p(), rt::va!());
                    }
                }
            }
            i += 1;
        }
        printf(c"]\n".p(), rt::va!());
    }

    pub unsafe fn has_attached_optimized_code(&self, isolate: IsolateForSandbox) -> bool {
        let result = self.get_attached_code_kinds(isolate);
        bitand(result, OPTIMIZED_JS_FUNCTION_CODE_KINDS_MASK).to_mask_type() != 0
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

    pub unsafe fn has_available_higher_tier_code_than(&self, isolate: IsolateForSandbox, kind: CodeKind) -> bool {
        self.has_available_higher_tier_code_than_with_filter(isolate, kind, JS_FUNCTION_CODE_KINDS_MASK)
    }

    /// As above but only considers available code kinds passing the filter mask.
    pub unsafe fn has_available_higher_tier_code_than_with_filter(
        &self,
        isolate: IsolateForSandbox,
        kind: CodeKind,
        filter_mask: Flags<i32, i32, i32>,
    ) -> bool {
        let kind_as_int_flag = code_kind_to_code_kind_flag(kind);
        rt::dcheck!(is_power_of_two_i32(kind_as_int_flag));
        // Smear right - any higher present bit means we have a higher tier available.
        let mask = kind_as_int_flag | kind_as_int_flag.wrapping_sub(1);
        let masked_available_kinds = bitand(self.get_available_code_kinds(isolate), filter_mask);
        bitand(masked_available_kinds, Flags::<i32, i32, i32>::with_mask(!mask)).to_mask_type() != 0
    }

    pub unsafe fn has_available_optimized_code(&self, isolate: IsolateForSandbox) -> bool {
        let result = self.get_available_code_kinds(isolate);
        bitand(result, OPTIMIZED_JS_FUNCTION_CODE_KINDS_MASK).to_mask_type() != 0
    }

    pub unsafe fn has_attached_code_kind(&self, isolate: IsolateForSandbox, kind: CodeKind) -> bool {
        let result = self.get_attached_code_kinds(isolate);
        bitand_4(result, code_kind_to_code_kind_flag(kind)).to_mask_type() != 0
    }

    pub unsafe fn has_available_code_kind(&self, isolate: IsolateForSandbox, kind: CodeKind) -> bool {
        let result = self.get_available_code_kinds(isolate);
        bitand_4(result, code_kind_to_code_kind_flag(kind)).to_mask_type() != 0
    }
}

/// Returns false if no highest tier exists (i.e. the function is not compiled),
/// otherwise returns true and sets highest_tier.
pub unsafe fn highest_tier_of(kinds: Flags<i32, i32, i32>, highest_tier: Ptr<CodeKind>) -> bool {
    // DCHECK_EQ((kinds & ~JS_FUNCTION_CODE_KINDS_MASK), 0);
    // Higher tiers > lower tiers.
    const { assert!(CodeKind::TURBOFAN_JS as u8 > CodeKind::INTERPRETED_FUNCTION as u8) };
    if kinds.to_mask_type() == 0 {
        return false;
    }
    let highest_tier_log2 = 31u32.wrapping_sub(count_leading_zeros_u32(kinds.to_mask_type() as u32)) as i32;
    rt::dcheck!(code_kind_is_js_function(CodeKind::from_raw(highest_tier_log2 as u8)));
    *highest_tier.m() = CodeKind::from_raw(highest_tier_log2 as u8);
    true
}

impl JSFunction {
    pub unsafe fn get_active_tier(&self, isolate: IsolateForSandbox) -> optional_2<CodeKind> {
        let mut highest_tier = CodeKind::BYTECODE_HANDLER;
        if !highest_tier_of(self.get_available_code_kinds(isolate), highest_tier.p()) {
            return optional_2::new();
        }
        optional_2::from_value(highest_tier)
    }

    pub unsafe fn active_tier_is_ignition(&self, isolate: IsolateForSandbox) -> bool {
        eq_value_code_kind(Ptr::to(&mut self.get_active_tier(isolate)), Ptr::to(&mut CodeKind::INTERPRETED_FUNCTION))
    }

    pub unsafe fn active_tier_is_baseline(&self, isolate: IsolateForSandbox) -> bool {
        eq_value_code_kind(Ptr::to(&mut self.get_active_tier(isolate)), Ptr::to(&mut CodeKind::BASELINE))
    }

    pub unsafe fn active_tier_is_maglev(&self, isolate: IsolateForSandbox) -> bool {
        eq_value_code_kind(Ptr::to(&mut self.get_active_tier(isolate)), Ptr::to(&mut CodeKind::MAGLEV))
    }

    pub unsafe fn active_tier_is_turbofan(&self, isolate: IsolateForSandbox) -> bool {
        eq_value_code_kind(Ptr::to(&mut self.get_active_tier(isolate)), Ptr::to(&mut CodeKind::TURBOFAN_JS))
    }

    /// Similar to SharedFunctionInfo::can_discard_compiled. Returns true, if the
    /// attached code can be recreated at a later point by replacing it with
    /// compile_lazy.
    pub unsafe fn can_discard_compiled(&self, isolate: IsolateForSandbox) -> bool {
        // Essentially, what we are asking here is, has this function been compiled
        // from JS code? We can currently tell only indirectly, by looking at
        // available code kinds. If any JS code kind exists, we can discard.
        //
        // Attached optimized code that is marked for deoptimization will not show up
        // in the list of available code kinds, thus we must check for it manually.
        //
        // Note that when the function has not yet been compiled we also return
        // false; that's fine, since nothing must be discarded in that case.
        if code_kind_is_optimized_js_function(self.code(isolate).kind()) {
            return true;
        }
        let result = self.get_available_code_kinds(isolate);
        bitand(result, JS_FUNCTION_CODE_KINDS_MASK).to_mask_type() != 0
    }

    pub unsafe fn get_function_prototype(
        isolate: Ptr<Isolate>,
        function: DirectHandle<Self>,
    ) -> DirectHandle<Object, Handle<Object>> {
        if !function.has_prototype() {
            // Disable temporary object tracking when lazily allocating .prototype for
            // permanent functions. This prevents new permanent objects from being
            // confused with dead temporary objects that left behind stale ranges.
            rt::scoped!(
                OptionalDisableTemporaryObjectTracking,
                no_temp_tracking = OptionalDisableTemporaryObjectTracking::new()
            );
            if !isolate.debug().is_temporary_object(DirectHandle::from_direct_handle_js_function(function)) {
                no_temp_tracking.emplace_with_arg_2::<Ptr<Debug>, Ptr<Debug>>(Ptr::to(&mut isolate.debug()));
            }
            let proto = isolate.factory().new_function_prototype(function);
            Self::set_prototype(isolate, function, DirectHandle::from_direct_handle_js_object(proto));
        }
        DirectHandle::<Object, Handle<Object>>::with_object_object(function.prototype().base, isolate)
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
    pub unsafe fn request_optimization(&self, isolate: Ptr<Isolate>, target_kind: CodeKind, mut mode: ConcurrencyMode) {
        if !isolate.concurrent_recompilation_enabled() || isolate.bootstrapper().is_active() {
            mode = ConcurrencyMode::Synchronous;
        }
        rt::dcheck!(code_kind_is_optimized_js_function(target_kind));
        rt::dcheck!(
            !self.is_compiled(IsolateForSandbox::from_isolate(isolate))
                || self.active_tier_is_ignition(IsolateForSandbox::from_isolate(isolate))
                || self.active_tier_is_baseline(IsolateForSandbox::from_isolate(isolate))
                || self.active_tier_is_maglev(IsolateForSandbox::from_isolate(isolate))
        );
        rt::dcheck!(!self.active_tier_is_turbofan(IsolateForSandbox::from_isolate(isolate)));
        // DCHECK(shared()->has_bytecode_array());
        // DCHECK(shared()->allows_lazy_compilation() || !shared()->optimization_disabled(target_kind));
        if is_concurrent(mode) {
            if self.tiering_in_progress() {
                if V8_FLAGS.trace_concurrent_recompilation.to_value() {
                    printf(c"  ** Not marking ".p(), rt::va!());
                    short_print(TaggedObject::from_heap_object(self.base.base.base.base.p()), *stdout.p());
                    printf(c" -- already in optimization queue.\n".p(), rt::va!());
                }
                return;
            }
            if V8_FLAGS.trace_concurrent_recompilation.to_value() {
                printf(c"  ** Marking ".p(), rt::va!());
                short_print(TaggedObject::from_heap_object(self.base.base.base.base.p()), *stdout.p());
                printf(c" for concurrent %s recompilation.\n".p(), rt::va!(code_kind_to_string(target_kind)));
            }
        }
        let jdt = isolate.js_dispatch_table();
        match target_kind {
            CodeKind::MAGLEV => match mode {
                ConcurrencyMode::Concurrent => {
                    jdt.set_tiering_request(
                        self.dispatch_handle(),
                        tiering_builtin::START_MAGLEV_OPTIMIZE_JOB,
                        isolate,
                    );
                }
                ConcurrencyMode::Synchronous => {
                    jdt.set_tiering_request(self.dispatch_handle(), tiering_builtin::OPTIMIZE_MAGLEV_EAGER, isolate);
                }
            },
            CodeKind::TURBOFAN_JS => match mode {
                ConcurrencyMode::Concurrent => {
                    jdt.set_tiering_request(
                        self.dispatch_handle(),
                        tiering_builtin::START_TURBOFAN_OPTIMIZE_JOB,
                        isolate,
                    );
                }
                ConcurrencyMode::Synchronous => {
                    jdt.set_tiering_request(self.dispatch_handle(), tiering_builtin::OPTIMIZE_TURBOFAN_EAGER, isolate);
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
        &self,
        isolate: Ptr<Isolate>,
        kind: BudgetModification,
        override_active_tier: optional_2<CodeKind>,
    ) {
        let current = self.raw_feedback_cell().interrupt_budget();
        let mut new_budget =
            TieringManager::interrupt_budget_for(isolate, Tagged::from_ptr(self.p()), override_active_tier);
        match kind {
            BudgetModification::Raise => {
                new_budget = current.max(new_budget);
            }
            BudgetModification::Reduce => {
                new_budget = current.min(new_budget);
            }
            BudgetModification::Reset => {}
        }
        self.raw_feedback_cell().set_interrupt_budget(new_budget);
    }
}

impl JSFunctionOrBoundFunctionOrWrappedFunction {
    /// https://tc39.es/proposal-shadowrealm/#sec-copynameandlength
    pub unsafe fn copy_name_and_length(
        isolate: Ptr<Isolate>,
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
            <DirectHandle<AccessorInfo>>::from_handle(isolate.factory().function_length_accessor());
        rt::local!(
            length_lookup = LookupIterator::construct_with_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(target),
                DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
                DirectHandle::from_direct_handle_js_receiver(target),
                LookupIteratorConfiguration::OWN
            )
        );
        if !is_js_function_heap_object(target.deref().base)
            || !matches!(length_lookup.state(), LookupIteratorState::ACCESSOR)
            || !LookupIterator::get_accessors(length_lookup.raw())
                .is_identical_to_direct_handle_2(function_length_accessor)
        {
            let mut length = DirectHandle::<Object, Handle<Object>>::with_object_object(
                TaggedObject::from_tagged_impl(Smi::zero().base),
                isolate,
            );
            let attributes = JSReceiver::get_property_attributes(length_lookup);
            if attributes.is_nothing() {
                return nothing::<bool>();
            }
            if attributes.from_just() != ABSENT {
                let mut target_length = DirectHandle::<Object, Handle<Object>>::new();
                assign_return_on_exception_5!(target_length.p(), Object::get_property(length_lookup, false));
                if is_number(target_length.deref_object()) {
                    length = DirectHandle::<Object, Handle<Object>>::from_handle_number(
                        isolate.factory().new_number_young(rt::max(
                            0.0f64,
                            double_to_integer(Object::number_value_object(target_length.deref_object()))
                                - arg_count as f64,
                        )),
                    );
                }
            }
            rt::local!(it = LookupIterator::construct_with_lookup_start_object(isolate, DirectHandle::<JSAny, Handle<JSAny>>::from_direct_handle_js_function_or_bound_function_or_wrapped_function(function), DirectHandle::from_handle_internalized_string(isolate.factory().length_string()), DirectHandle::<JSAny, Handle<JSAny>>::from_direct_handle_js_function_or_bound_function_or_wrapped_function(function), LookupIteratorConfiguration::DEFAULT));
            rt::dcheck!(matches!(it.state(), LookupIteratorState::ACCESSOR));
            if JSObject::define_own_property_ignore_attributes_object_direct_handle(
                it,
                length,
                it.property_attributes(),
                AccessorInfoHandling::DONT_FORCE_FIELD,
                EnforceDefineSemantics::Set,
            )
            .is_empty()
            {
                return nothing::<bool>();
            }
        }
        // Setup the "name" property based on the "name" of the {target}.
        // If the target's name is the default JSFunction accessor, we can keep the
        // accessor that's installed by default on the
        // JSBoundFunction/JSWrappedFunction. It lazily computes the value from the
        // underlying internal name.
        let function_name_accessor =
            <DirectHandle<AccessorInfo>>::from_handle(isolate.factory().function_name_accessor());
        rt::local!(
            name_lookup = LookupIterator::construct_with_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(target),
                DirectHandle::from_handle_internalized_string(isolate.factory().name_string()),
                DirectHandle::from_direct_handle_js_receiver(target),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        if !is_js_function_heap_object(target.deref().base)
            || !matches!(name_lookup.state(), LookupIteratorState::ACCESSOR)
            || !LookupIterator::get_accessors(name_lookup.raw()).is_identical_to_direct_handle_2(function_name_accessor)
            || (name_lookup.is_found() && !name_lookup.holder_is_receiver())
        {
            let mut target_name = DirectHandle::<Object, Handle<Object>>::new();
            assign_return_on_exception_5!(target_name.p(), Object::get_property(name_lookup, false));
            let mut name = <DirectHandle<String>>::new();
            if is_string(target_name.deref_object()) {
                if !Name::to_function_name(
                    isolate,
                    DirectHandle::from_direct_handle(cast::<String, Object, _, _>(target_name)),
                )
                .to(name.p())
                {
                    rt::dcheck!(isolate.has_exception());
                    return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                }
                if !prefix.is_null() {
                    if !isolate
                        .factory()
                        .new_cons_string_left_direct_handle(prefix, name, AllocationType::Young)
                        .to(name.p())
                    {
                        rt::dcheck!(isolate.has_exception());
                        return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                    }
                }
            } else if prefix.is_null() {
                name = <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().empty_string());
            } else {
                name = prefix;
            }
            rt::local!(it = LookupIterator::construct(isolate, DirectHandle::<JSAny, Handle<JSAny>>::from_direct_handle_js_function_or_bound_function_or_wrapped_function(function), DirectHandle::from_handle_internalized_string(isolate.factory().name_string()), LookupIteratorConfiguration::DEFAULT));
            rt::dcheck!(matches!(it.state(), LookupIteratorState::ACCESSOR));
            if JSObject::define_own_property_ignore_attributes_string(
                it,
                name,
                it.property_attributes(),
                AccessorInfoHandling::DONT_FORCE_FIELD,
                EnforceDefineSemantics::Set,
            )
            .is_empty()
            {
                return nothing::<bool>();
            }
        }
        just(true)
    }
}

impl JSBoundFunction {
    pub unsafe fn get_name(isolate: Ptr<Isolate>, mut function: DirectHandle<Self>) -> MaybeHandle<String> {
        let prefix = Handle_2::<String>::from_handle(isolate.factory().bound__string());
        let mut target_name = prefix;
        let factory = isolate.factory();
        // Concatenate the "bound " up to the last non-bound target.
        while is_js_bound_function_heap_object(function.bound_target_function().base) {
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_3!(
                target_name.p(),
                factory.new_cons_string_left_handle(prefix, target_name, AllocationType::Young)
            );
            function = direct_handle_tagged::<Self, _, Handle_2<Self>>(
                cast::<Self, JSCallable, _, Tagged<Self>>(function.bound_target_function()),
                isolate,
            );
        }
        if is_js_wrapped_function_heap_object(function.bound_target_function().base) {
            let target = <DirectHandle<JSWrappedFunction>>::with_object(
                cast::<JSWrappedFunction, JSCallable, _, Tagged<JSWrappedFunction>>(function.bound_target_function()),
                isolate,
            );
            let mut name = Handle_2::<String>::new();
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_3!(name.p(), JSWrappedFunction::get_name(isolate, target));
            return factory.new_cons_string_left_handle(target_name, name, AllocationType::Young);
        }
        if is_js_function_heap_object(function.bound_target_function().base) {
            let target = <DirectHandle<JSFunction>>::with_object(
                cast::<JSFunction, JSCallable, _, Tagged<JSFunction>>(function.bound_target_function()),
                isolate,
            );
            let mut name = JSFunction::get_name(isolate, target);
            return factory.new_cons_string_left_handle(target_name, name, AllocationType::Young);
        }
        // This will omit the proper target name for bound JSProxies.
        MaybeHandle::from_handle(target_name)
    }

    pub unsafe fn get_length(isolate: Ptr<Isolate>, mut function: DirectHandle<Self>) -> Maybe<u32> {
        let mut nof_bound_arguments = *Ptr::to(&mut function.bound_arguments().ulength()).value_move();
        while is_js_bound_function_heap_object(function.bound_target_function().base) {
            function = direct_handle_tagged::<Self, _, Handle_2<Self>>(
                cast::<Self, JSCallable, _, Tagged<Self>>(function.bound_target_function()),
                isolate,
            );
            // Make sure we never overflow {nof_bound_arguments}, the number of
            // arguments of a function is strictly limited by the max length of an
            // JSAarray, Smi::MAX_VALUE is thus a reasonably good overestimate.
            let mut length = *Ptr::to(&mut function.bound_arguments().ulength()).value_move();
            if (Smi::MAX_VALUE as u32).wrapping_sub(nof_bound_arguments) > length {
                nof_bound_arguments = nof_bound_arguments.wrapping_add(length);
            } else {
                nof_bound_arguments = Smi::MAX_VALUE as u32;
            }
        }
        if is_js_wrapped_function_heap_object(function.bound_target_function().base) {
            let target = <DirectHandle<JSWrappedFunction>>::with_object(
                cast::<JSWrappedFunction, JSCallable, _, Tagged<JSWrappedFunction>>(function.bound_target_function()),
                isolate,
            );
            let mut target_length: u32 = 0;
            if !JSWrappedFunction::get_length(isolate, target).to(target_length.p()) {
                rt::dcheck!(isolate.has_exception());
                return Maybe::<u32>::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
            }
            let mut length: u32 = 0;
            if target_length > nof_bound_arguments {
                length = target_length.wrapping_sub(nof_bound_arguments);
            }
            return just_copy(length);
        }
        // All non JSFunction targets get a direct property and don't use this
        // accessor.
        let target = <DirectHandle<JSFunction>>::with_object(
            cast::<JSFunction, JSCallable, _, Tagged<JSFunction>>(function.bound_target_function()),
            isolate,
        );
        let mut target_length = target.length();
        let mut length: u32 = 0;
        if target_length > nof_bound_arguments {
            length = target_length.wrapping_sub(nof_bound_arguments);
        }
        just_copy(length)
    }

    /// The bound function's string representation implemented according
    /// to ES6 section 19.2.3.5 Function.prototype.toString ( ).
    pub unsafe fn to_string(isolate: Ptr<Isolate>, function: DirectHandle<Self>) -> DirectHandle<String> {
        DirectHandle::from_handle_internalized_string(isolate.factory().function_native_code_string())
    }
}

impl JSWrappedFunction {
    pub unsafe fn get_name(isolate: Ptr<Isolate>, function: DirectHandle<Self>) -> MaybeHandle<String> {
        stack_check!(isolate, MaybeHandle::<String>::new());
        let factory = isolate.factory();
        let target_name = Handle_2::<String>::from_handle(factory.empty_string());
        let target = <DirectHandle<JSReceiver>>::with_object(
            <Tagged<JSReceiver>>::from_tagged_union(function.wrapped_target_function()),
            isolate,
        );
        if is_js_bound_function_heap_object(target.deref().base) {
            return JSBoundFunction::get_name(
                isolate,
                direct_handle_tagged(
                    cast::<JSBoundFunction, JSCallable, _, Tagged<JSBoundFunction>>(function.wrapped_target_function()),
                    isolate,
                ),
            );
        } else if is_js_function_heap_object(target.deref().base) {
            return MaybeHandle::from_handle(JSFunction::get_name(
                isolate,
                direct_handle_tagged(
                    cast::<JSFunction, JSCallable, _, Tagged<JSFunction>>(function.wrapped_target_function()),
                    isolate,
                ),
            ));
        }
        // This will omit the proper target name for bound JSProxies.
        MaybeHandle::from_handle(target_name)
    }

    pub unsafe fn get_length(isolate: Ptr<Isolate>, function: DirectHandle<Self>) -> Maybe<u32> {
        stack_check!(isolate, nothing::<u32>());
        let target = <DirectHandle<JSReceiver>>::with_object(
            <Tagged<JSReceiver>>::from_tagged_union(function.wrapped_target_function()),
            isolate,
        );
        if is_js_bound_function_heap_object(target.deref().base) {
            return JSBoundFunction::get_length(
                isolate,
                direct_handle_tagged(
                    cast::<JSBoundFunction, JSCallable, _, Tagged<JSBoundFunction>>(function.wrapped_target_function()),
                    isolate,
                ),
            );
        }
        // All non JSFunction targets get a direct property and don't use this
        // accessor.
        just(cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(target).length())
    }

    /// The wrapped function's string representation implemented according
    /// to ES6 section 19.2.3.5 Function.prototype.toString ( ).
    pub unsafe fn to_string(isolate: Ptr<Isolate>, function: DirectHandle<Self>) -> DirectHandle<String> {
        DirectHandle::from_handle_internalized_string(isolate.factory().function_native_code_string())
    }

    /// https://tc39.es/proposal-shadowrealm/#sec-wrappedfunctioncreate
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        creation_context: DirectHandle<NativeContext>,
        mut value: DirectHandle<JSReceiver>,
    ) -> MaybeDirectHandle<Object> {
        // The value must be a callable according to the specification.
        // DCHECK(is_callable(*value));
        // The intermediate wrapped functions are not user-visible. And calling a
        // wrapped function won't cause a side effect in the creation realm.
        // Unwrap here to avoid nested unwrapping at the call site.
        if is_js_wrapped_function_heap_object(value.deref().base) {
            let target_wrapped = cast::<Self, JSReceiver, _, DirectHandle<Self>>(value);
            value = <DirectHandle<JSReceiver>>::from_direct_handle_js_callable(direct_handle_tagged(
                target_wrapped.wrapped_target_function(),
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
        let wrapped = isolate
            .factory()
            .new_js_wrapped_function(creation_context, DirectHandle::from_direct_handle_js_receiver(value));
        // 7. Let result be CopyNameAndLength(wrapped, Target, "wrapped").
        let is_abrupt = JSFunctionOrBoundFunctionOrWrappedFunction::copy_name_and_length(
            isolate,
            <DirectHandle<JSFunctionOrBoundFunctionOrWrappedFunction>>::from_direct_handle_js_wrapped_function(wrapped),
            value,
            DirectHandle::new(),
            0,
        );
        // 8. If result is an Abrupt Completion, throw a TypeError exception.
        if is_abrupt.is_nothing() {
            rt::dcheck!(isolate.has_exception());
            if isolate.is_execution_terminating() {
                return MaybeDirectHandle::new();
            }
            let exception = DirectHandle::<Object, Handle<Object>>::with_object_object(isolate.exception(), isolate);
            isolate.clear_exception();
            // The type_error thrown is created with creation Realm's type_error
            // constructor instead of the executing Realm's.
            let type_error_function =
                <DirectHandle<JSFunction>>::with_object(creation_context.type_error_function(), isolate);
            let string = Object::no_side_effects_to_string(isolate, exception);
            throw_new_error!(
                isolate,
                new_error_js_function_string_direct_handle(type_error_function, MessageTemplate::CannotWrap, string)
            );
        }
        // DCHECK(is_abrupt.from_just());
        // 9. Return wrapped.
        MaybeDirectHandle::<Object>::from_direct_handle_js_wrapped_function(wrapped)
    }
}

impl JSFunction {
    pub unsafe fn get_name(isolate: Ptr<Isolate>, function: DirectHandle<Self>) -> Handle_2<String> {
        if function.shared().name_should_print_as_anonymous() {
            return Handle_2::from_handle(isolate.factory().anonymous_string());
        }
        handle(function.shared().name(), isolate)
    }

    pub unsafe fn ensure_closure_feedback_cell_array(isolate: Ptr<Isolate>, function: DirectHandle<Self>) {
        // DCHECK(function->shared()->is_compiled());
        // DCHECK(function->shared()->has_feedback_metadata());
        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), isolate);
        // DCHECK(shared->has_bytecode_array());
        let has_closure_feedback_cell_array =
            function.has_closure_feedback_cell_array() || function.has_feedback_vector();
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
            function.raw_feedback_cell().base.base.eq(isolate.factory().many_closures_cell().deref().base.base);
        let feedback_cell_array = ClosureFeedbackCellArray::make(isolate, shared, AllocationType::Young);
        if allocate_new_feedback_cell {
            let feedback_cell = isolate.factory().new_one_closure_cell(feedback_cell_array);
            // This is a rare case where we copy the dispatch entry from a JSFunction
            // to its FeedbackCell instead of the other way around.
            // TODO(42204201): investigate whether this can be avoided so that we only
            // ever copy a dispatch handle from a FeedbackCell to a JSFunction. That
            // would probably require refactoring the way JSFunctions are built so that
            // we always allocate a FeedbackCell up front (if needed).
            // DCHECK_NE(function->dispatch_handle(), NULL_JS_DISPATCH_HANDLE);
            // The feedback cell should never contain context specialized code.
            // DCHECK(!function->code(isolate)->is_context_specialized());
            feedback_cell.set_dispatch_handle(function.dispatch_handle());
            function.set_raw_feedback_cell_release_store_tag(
                feedback_cell.deref(),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            function.raw_feedback_cell().set_value_release_store_tag(
                TaggedUnion::from_tagged(feedback_cell_array.deref()),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        // Initialize the interrupt budget when initializing the feedback cell with
        // the closure feedback cell for the first time, whether the feedback cell
        // itself is new or not.
        function.set_interrupt_budget(isolate, BudgetModification::Reset, optional_2::new());
    }

    pub unsafe fn ensure_feedback_vector(
        isolate: Ptr<Isolate>,
        function: DirectHandle<Self>,
        compiled_scope: Ptr<IsCompiledScope>,
    ) {
        check!(compiled_scope.is_compiled(), c"compiled_scope->is_compiled()");
        // DCHECK(function->shared()->has_feedback_metadata());
        if function.has_feedback_vector() {
            return;
        }
        Self::create_and_attach_feedback_vector(isolate, function, compiled_scope);
    }

    pub unsafe fn create_and_attach_feedback_vector(
        isolate: Ptr<Isolate>,
        function: DirectHandle<Self>,
        compiled_scope: Ptr<IsCompiledScope>,
    ) {
        check!(compiled_scope.is_compiled(), c"compiled_scope->is_compiled()");
        // DCHECK(function->shared()->has_feedback_metadata());
        // DCHECK(!function->has_feedback_vector());
        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), isolate);
        // DCHECK(function->shared()->has_bytecode_array());
        Self::ensure_closure_feedback_cell_array(isolate, function);
        let closure_feedback_cell_array =
            <DirectHandle<ClosureFeedbackCellArray>>::with_object(function.closure_feedback_cell_array(), isolate);
        <DirectHandle<FeedbackVector>>::from_handle(FeedbackVector::make(
            isolate,
            shared,
            closure_feedback_cell_array,
            direct_handle_tagged(function.raw_feedback_cell(), isolate),
            compiled_scope,
        ));
        // ensure_closure_feedback_cell_array should handle the special case where we need
        // to allocate a new feedback cell. Please look at comment in that function
        // for more details.
        // DCHECK(function->raw_feedback_cell() != *isolate->factory()->many_closures_cell());
        // DCHECK_EQ(function->raw_feedback_cell()->value(), *feedback_vector);
        function.set_interrupt_budget(isolate, BudgetModification::Raise, optional_2::new());
        if V8_FLAGS.profile_guided_optimization.to_value()
            && V8_FLAGS.profile_guided_optimization_for_empty_feedback_vector.to_value()
            && *Ptr::to(&mut function.feedback_vector().length()).value_move() == 0
        {
            if matches!(function.shared().cached_tiering_decision(), CachedTieringDecision::EarlyMaglev) {
                function.request_optimization(isolate, CodeKind::MAGLEV, ConcurrencyMode::Concurrent);
            } else if matches!(function.shared().cached_tiering_decision(), CachedTieringDecision::EarlyTurbofan) {
                function.request_optimization(isolate, CodeKind::TURBOFAN_JS, ConcurrencyMode::Concurrent);
            }
        }
    }

    /// Initializes the feedback cell of |function|. In lite mode, this would be
    /// initialized to the closure feedback cell array that holds the feedback
    /// cells for create closure calls from this function. In the regular mode,
    /// this allocates feedback vector.
    pub unsafe fn initialize_feedback_cell(
        isolate: Ptr<Isolate>,
        function: DirectHandle<Self>,
        is_compiled_scope: Ptr<IsCompiledScope>,
        reset_budget_for_feedback_allocation: bool,
    ) {
        if function.has_feedback_vector() {
            check_eq_3!(*Ptr::to(&mut function.feedback_vector().length()).value_move(), function.feedback_vector().metadata().slot_count(), c"function->feedback_vector()->length().value() == function->feedback_vector()->metadata()->slot_count()");
            return;
        }
        let has_closure_feedback_cell_array = function.has_closure_feedback_cell_array();
        if has_closure_feedback_cell_array {
            check_eq!(*Ptr::to(&mut function.closure_feedback_cell_array().ulength()).value_move(), function.shared().feedback_metadata().create_closure_slot_count() as u32, c"function->closure_feedback_cell_array()->ulength().value() == static_cast<uint32_t>(function->shared() ->feedback_metadata() ->create_closure_slot_count())");
        }
        // We also need a feedback vector for certain log events, collecting type
        // profile and more precise code coverage.
        let needs_feedback_vector = !V8_FLAGS.lazy_feedback_allocation.to_value()
            || V8_FLAGS.log_function_events.to_value()
            || !isolate.is_best_effort_code_coverage()
            || !matches!(function.shared().cached_tiering_decision(), CachedTieringDecision::Pending);
        if needs_feedback_vector {
            Self::create_and_attach_feedback_vector(isolate, function, is_compiled_scope);
        } else if has_closure_feedback_cell_array {
            // Initialize the interrupt budget to the feedback vector allocation budget
            // after a bytecode flush. We retain the closure feedback cell array on
            // bytecode flush, so reset_budget_for_feedback_allocation is used to reset
            // the budget in this case.
            if reset_budget_for_feedback_allocation {
                function.set_interrupt_budget(isolate, BudgetModification::Reset, optional_2::new());
            }
        } else {
            Self::ensure_closure_feedback_cell_array(isolate, function);
        }
        // TODO(jgruber): Unduplicate these conditions from tiering-manager.cc.
        if !matches!(function.shared().cached_tiering_decision(), CachedTieringDecision::Pending)
            && can_compile_with_baseline(isolate, function.shared())
            && function.active_tier_is_ignition(IsolateForSandbox::from_isolate(isolate))
        {
            if V8_FLAGS.baseline_batch_compilation.to_value() {
                isolate.baseline_batch_compiler().enqueue_function(function);
            } else {
                let mut is_compiled_inner_scope = function.shared().is_compiled_scope_isolate(isolate);
                Compiler::compile_baseline(
                    isolate,
                    function,
                    ClearExceptionFlag::CLEAR_EXCEPTION,
                    is_compiled_inner_scope.p(),
                );
            }
        }
    }
}

/// Trigger initial map change dependency and optionally create a new initial
/// map instead of the old one.
pub unsafe fn set_instance_prototype(
    isolate: Ptr<Isolate>,
    function: DirectHandle<JSFunction>,
    old_initial_map: DirectHandle<Map>,
    prototype: DirectHandle<JSReceiver>,
) {
    // The function is already switched to a mode not containing initial map.
    // DCHECK(!function->has_initial_map());
    // Complete any in-object slack tracking that is in progress at this point
    // because it is still tracking the old copy.
    if old_initial_map.is_inobject_slack_tracking_in_progress() {
        MapUpdater::complete_inobject_slack_tracking(isolate, old_initial_map.deref());
    }
    // Make sure the initial map stays for essential JavaScript function objects
    // (the bootstrapper active case) and for some less common cases like builtin
    // function subclassing, while keeping lazy initial maps mode for regular
    // functions.
    if isolate.bootstrapper().is_active() || old_initial_map.instance_type() != instance_types::JS_OBJECT_TYPE {
        let new_map = <DirectHandle<Map>>::from_handle(Map::copy(
            isolate,
            old_initial_map,
            c"SetInstancePrototype".p(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        JSFunction::set_initial_map(
            isolate,
            function,
            new_map,
            DirectHandle::from_direct_handle_js_receiver(prototype),
        );
        // DCHECK_IMPLIES(!isolate->bootstrapper()->is_active(), *function !=
        //     function->native_context()->array_function());
    }
    // Deoptimize all code that embeds the previous initial map.
    DependentCode::deoptimize_dependency_groups_tagged_map(
        isolate,
        old_initial_map.deref(),
        Flags::from_flag(DependentCode::INITIAL_MAP_CHANGED_GROUP),
    );
}

impl JSFunction {
    pub unsafe fn set_prototype(
        isolate: Ptr<Isolate>,
        function: DirectHandle<Self>,
        value: DirectHandle<Object, Handle<Object>>,
    ) {
        // DCHECK(IsConstructor(*function) || is_generator_function(function->shared()->kind()));
        let mut old_initial_map = <DirectHandle<Map>>::new();
        // If the value is not a JSReceiver, switch to a Tuple2 mode where the
        // first field stores an initial map (if it exists) or an instance
        // prototype (the prototype used for constructing objects) and the second
        // field stores the non-instance prototype value. See
        // https://tc39.es/ecma262/#sec-ordinarycreatefromconstructor and
        // https://tc39.es/ecma262/#sec-getprototypefromconstructor.
        let new_instance_prototype: DirectHandle<JSReceiver>;
        if !is_js_receiver(value.deref_object()) {
            let mut pomd = PrototypeOrInitialMapData::new();
            if function.try_get_prototype_or_initial_map(pomd.p()) {
                if pomd.has_non_instance_prototype {
                    // The function is already in a non-instance prototype mode, changing
                    // the prototype value does not affect the state of initial map. Since
                    // we don't track constness of the non-instance prototype value, we
                    // just need to update the tuple.
                    pomd.non_instance_prototype_tuple.set_value2(
                        value.deref_object(),
                        RELAXED_STORE,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    return;
                }
                if pomd.has_initial_map {
                    old_initial_map = direct_handle_tagged::<Map, _, Handle_2<Map>>(pomd.initial_map, isolate);
                }
            }
            // The function is currently in instance prototype mode or prototype is not
            // initialized yet, switch it to non-instance prototype mode by allocating
            // a Tuple2.
            new_instance_prototype = direct_handle_tagged::<JSReceiver, _, Handle_2<JSReceiver>>(
                function.get_intrinsic_default_proto(),
                isolate,
            );
            // optimize_as_prototype machinery is not required because this object is
            // already a prototype.
            // DCHECK(new_instance_prototype->map()->is_prototype_map());
            let new_prototype_or_initial_map: DirectHandle<HeapObject>;
            if !old_initial_map.is_null()
                && old_initial_map.prototype().base.base.eq(new_instance_prototype.deref().base.base)
            {
                // We are setting the same prototype value, so initial map does not
                // change.
                new_prototype_or_initial_map = <DirectHandle<HeapObject>>::from_direct_handle_map(old_initial_map);
                // Bypass invalidation of the old initial map.
                old_initial_map = <DirectHandle<Map>>::new();
            } else {
                new_prototype_or_initial_map =
                    <DirectHandle<HeapObject>>::from_direct_handle_js_receiver(new_instance_prototype);
            }
            // Switch the function to non-instance prototype mode.
            let factory = isolate.factory();
            let tuple = factory.new_tuple2_relaxed_store_tag(
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(new_prototype_or_initial_map),
                value,
                RELAXED_STORE,
                AllocationType::Young,
            );
            function.set_prototype_or_initial_map(
                TaggedUnionMapJSReceiver::from_tagged(tuple.deref()),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            // New prototype value is a JSReceiver, i.e. instance prototype.
            new_instance_prototype = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(value);
            let mut raw_initial_map = <Tagged<Map>>::new();
            if function.try_get_initial_map(raw_initial_map.p()) {
                // Function has initial map.
                if raw_initial_map.prototype().base.base.eq(new_instance_prototype.deref().base.base) {
                    // We are setting the same prototype value, so initial map does not
                    // change. Just switch the function to instance prototype mode.
                    function.set_prototype_or_initial_map(
                        TaggedUnionMapJSReceiver::from_tagged(raw_initial_map),
                        RELEASE_STORE,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    return;
                }
                // Old initial map can't be reused. Fall through to switch the function
                // to instance prototype mode.
                old_initial_map = direct_handle_tagged::<Map, _, Handle_2<Map>>(raw_initial_map, isolate);
            }
            // Switch function to instance prototype mode and let the initial map
            // be created lazily when needed.
            function.set_prototype_or_initial_map(
                TaggedUnionMapJSReceiver::from_tagged(new_instance_prototype.deref()),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            if is_js_object_that_can_be_tracked_as_prototype_heap_object(new_instance_prototype.deref().base) {
                // Optimize as prototype to detach it from its transition tree.
                JSObject::optimize_as_prototype(cast::<JSObject, JSReceiver, _, _>(new_instance_prototype), true);
            }
        }
        if !old_initial_map.is_null() {
            // The function used to have initial map, notify the old initial map
            // users about the function's prototype change.
            set_instance_prototype(isolate, function, old_initial_map, new_instance_prototype);
        }
    }

    pub unsafe fn set_initial_map(
        isolate: Ptr<Isolate>,
        function: DirectHandle<Self>,
        initial_map: DirectHandle<Map>,
        prototype: DirectHandle<JSPrototype, Handle<JSPrototype>>,
    ) {
        Self::set_initial_map_with_constructor(isolate, function, initial_map, prototype, function);
    }

    pub unsafe fn set_initial_map_with_constructor(
        isolate: Ptr<Isolate>,
        function: DirectHandle<Self>,
        initial_map: DirectHandle<Map>,
        prototype: DirectHandle<JSPrototype, Handle<JSPrototype>>,
        constructor: DirectHandle<Self>,
    ) {
        if initial_map.prototype().base.base.ne(prototype.deref_2().base.base) {
            Map::set_prototype_isolate(isolate, initial_map, prototype, true);
        }
        initial_map.set_constructor(
            TaggedObject::from_tagged_impl(constructor.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Set initial map while keeping the instance/non-instance prototype mode
        // intact.
        let mut pomd = PrototypeOrInitialMapData::new();
        if function.try_get_prototype_or_initial_map(pomd.p()) && pomd.has_non_instance_prototype {
            pomd.non_instance_prototype_tuple.set_value1(
                TaggedObject::from_tagged_impl(initial_map.deref().base.base),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            function.set_prototype_or_initial_map(
                TaggedUnionMapJSReceiver::from_tagged(initial_map.deref()),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        if V8_FLAGS.log_maps.to_value() {
            if V8_FLAGS.log.to_value() {
                isolate.v8_file_logger().map_event(
                    c"InitialMap".p(),
                    <DirectHandle<Map>>::new(),
                    initial_map,
                    Ptr::new(rt::EMPTY.as_ptr()),
                    <DirectHandle<HeapObject>>::from_handle_string(SharedFunctionInfo::debug_name(
                        isolate,
                        direct_handle_tagged(function.shared(), isolate),
                        AllowAllocation::new(true),
                    )),
                );
            }
        }
    }

    pub unsafe fn ensure_has_initial_map(isolate: Ptr<Isolate>, function: DirectHandle<Self>) {
        // DCHECK(function->has_prototype_slot());
        // DCHECK(IsConstructor(*function) || is_resumable_function(function->shared()->kind()));
        if function.has_initial_map() {
            return;
        }
        let expected_nof_properties = Self::calculate_expected_nof_properties(isolate, function);
        // {calculate_expected_nof_properties} can have had the side effect of creating
        // the initial map (e.g. it could have triggered an optimized compilation
        // whose dependency installation reentered {ensure_has_initial_map}).
        if function.has_initial_map() {
            return;
        }
        // Create a new map with the size and number of in-object properties suggested
        // by the function.
        let instance_type: InstanceType = if is_resumable_function(function.shared().kind()) {
            if is_async_generator_function(function.shared().kind()) {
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
            instance_size.p(),
            inobject_properties.p(),
        );
        let creation_context = <DirectHandle<NativeContext>>::with_object(function.native_context(), isolate);
        let map = isolate.factory().new_contextful_map_native_context(
            creation_context,
            instance_type,
            instance_size,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            inobject_properties,
            AllocationType::Map,
        );
        // Fetch or allocate prototype.
        let prototype: DirectHandle<JSReceiver>;
        if function.has_instance_prototype() {
            prototype =
                direct_handle_tagged::<JSReceiver, _, Handle_2<JSReceiver>>(function.instance_prototype(), isolate);
            map.set_prototype(TaggedUnion::from_tagged(prototype.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            // DCHECK(!function->has_non_instance_prototype());
            prototype = <DirectHandle<JSReceiver>>::from_direct_handle_js_object(
                isolate.factory().new_function_prototype(function),
            );
            Map::set_prototype_isolate(isolate, map, DirectHandle::from_direct_handle_js_receiver(prototype), true);
        }
        // DCHECK(map->has_fast_object_elements());
        // Finally link initial map and constructor function.
        // This is a CHECK since the prototype could be Null according to the type
        // system.
        // TODO(leszeks): Figure out if this CHECK is needed.
        check!(is_js_receiver_heap_object(prototype.deref().base), c"IsJSReceiver(*prototype)");
        // Initialize slack tracking before publishing the map to concurrent readers.
        map.start_inobject_slack_tracking();
        Self::set_initial_map(isolate, function, map, DirectHandle::from_direct_handle_js_receiver(prototype));
    }
}

pub unsafe fn fast_initialize_derived_map(
    isolate: Ptr<Isolate>,
    new_target: DirectHandle<JSFunction>,
    constructor: DirectHandle<JSFunction>,
    constructor_initial_map: DirectHandle<Map>,
) -> bool {
    // Use the default intrinsic prototype instead.
    if !new_target.has_prototype_slot() {
        return false;
    }
    // Check that |function|'s initial map still in sync with the |constructor|,
    // otherwise we must create a new initial map for |function|.
    if new_target.has_initial_map() && new_target.initial_map().get_constructor().eq(constructor.deref().base.base) {
        // DCHECK(is_js_receiver(new_target->instance_prototype()));
        return true;
    }
    let instance_type = constructor_initial_map.instance_type();
    // DCHECK(CanSubclassHaveInobjectProperties(instance_type));
    // Create a new map with the size and number of in-object properties
    // suggested by |function|.

    // Link initial map and constructor function if the new.target is actually a
    // subclass constructor.
    if !is_derived_constructor(new_target.shared().kind()) {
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
    let expected_nof_properties = (constructor.shared().expected_nof_properties() as i32)
        .max(JSFunction::calculate_expected_nof_properties(isolate, new_target));
    JSFunction::calculate_instance_size_helper(
        instance_type,
        embedder_fields,
        expected_nof_properties,
        instance_size.p(),
        in_object_properties.p(),
    );
    let pre_allocated = constructor_initial_map
        .get_in_object_properties()
        .wrapping_sub(constructor_initial_map.unused_property_fields());
    check_le!(
        constructor_initial_map.used_instance_size(),
        instance_size,
        c"constructor_initial_map->UsedInstanceSize() <= instance_size"
    );
    let unused_property_fields = in_object_properties.wrapping_sub(pre_allocated);
    let map = <DirectHandle<Map>>::from_handle(Map::copy_initial_map_with_instance_size(
        isolate,
        constructor_initial_map,
        instance_size,
        in_object_properties,
        unused_property_fields,
    ));
    map.set_new_target_is_base(false);
    // Initialize slack tracking before publishing the map to concurrent readers.
    map.set_construction_counter(Map::NO_SLACK_TRACKING);
    map.start_inobject_slack_tracking();
    let prototype = <DirectHandle<JSReceiver>>::with_object(new_target.instance_prototype(), isolate);
    JSFunction::set_initial_map_with_constructor(
        isolate,
        new_target,
        map,
        DirectHandle::from_direct_handle_js_receiver(prototype),
        constructor,
    );
    // DCHECK(is_js_receiver(new_target->instance_prototype()));
    true
}

impl JSFunction {
    pub unsafe fn get_derived_map(
        isolate: Ptr<Isolate>,
        constructor: DirectHandle<Self>,
        new_target: DirectHandle<JSReceiver>,
    ) -> MaybeHandle<Map> {
        Self::ensure_has_initial_map(isolate, constructor);
        let mut constructor_initial_map = <DirectHandle<Map>>::with_object(constructor.initial_map(), isolate);
        if new_target.deref().base.base.eq(constructor.deref().base.base) {
            return MaybeHandle::from_handle(indirect_handle_with_isolate(constructor_initial_map, isolate));
        }
        // Fast case, new.target is a subclass of constructor. The map is cacheable
        // (and may already have been cached). new.target.prototype is guaranteed to
        // be a JSReceiver.
        let new_target_instance_type = new_target.map().instance_type();
        if is_js_function(new_target_instance_type) {
            let function = cast::<Self, JSReceiver, _, DirectHandle<Self>>(new_target);
            if fast_initialize_derived_map(isolate, function, constructor, constructor_initial_map) {
                return MaybeHandle::from_handle(handle::<_, Handle_2<Map>>(function.initial_map(), isolate));
            }
        }
        // Slow path, new.target is either a proxy object or can't cache the map.
        // new.target.prototype is not guaranteed to be a JSReceiver, and may need to
        // fall back to the intrinsicDefaultProto.
        let mut prototype = DirectHandle::<Object, Handle<Object>>::new();
        if is_js_function(new_target_instance_type)
            && cast::<Self, JSReceiver, _, DirectHandle<Self>>(new_target).has_prototype_slot()
        {
            let function = cast::<Self, JSReceiver, _, DirectHandle<Self>>(new_target);
            // Make sure the new.target.prototype is cached.
            Self::ensure_has_initial_map(isolate, function);
            prototype = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(direct_handle_tagged(
                function.prototype(),
                isolate,
            ));
        } else {
            // The new.target is a constructor but it's not a JSFunction with
            // a prototype slot, so get the prototype property.
            let prototype_string =
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().prototype_string());
            if !JSReceiver::get_property(isolate, new_target, DirectHandle::from_direct_handle(prototype_string))
                .to_direct_handle(prototype.p())
            {
                rt::dcheck!(isolate.has_exception());
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // The above prototype lookup might change the constructor and its
            // prototype, hence we have to reload the initial map.
            Self::ensure_has_initial_map(isolate, constructor);
            constructor_initial_map = direct_handle_tagged::<Map, _, Handle_2<Map>>(constructor.initial_map(), isolate);
        }
        // If prototype is not a JSReceiver, fetch the intrinsicDefaultProto from the
        // correct realm. Rather than directly fetching the .prototype, we fetch the
        // constructor that points to the .prototype. This relies on
        // constructor.prototype being FROZEN for those constructors.
        if !is_js_receiver(prototype.deref_object()) {
            let mut native_context = <DirectHandle<NativeContext>>::new();
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_3!(native_context.p(), JSReceiver::get_function_realm(new_target));
            let maybe_index =
                DirectHandle::<Object, Handle<Object>>::from_handle(JSReceiver::get_data_property_isolate(
                    isolate,
                    DirectHandle::from_direct_handle_js_function(constructor),
                    DirectHandle::from_handle_symbol(isolate.factory().native_context_index_symbol()),
                    AllowAllocation::new(true),
                ));
            let index = ContextField::from_raw(if HeapObject::is_smi_object(maybe_index.deref_object()) {
                Smi::to_int(maybe_index.deref_object())
            } else {
                ContextField::OBJECT_FUNCTION_INDEX as i32
            } as u32);
            let mut maybe_realm_constructor = DirectHandle::<Object, Handle<Object>>::with_object_object(
                native_context.get_no_cell(index as i32),
                isolate,
            );
            if is_undefined_object(maybe_realm_constructor.deref_object()) {
                // The constructor might belong to a lazily initialized part of the
                // context. Try to initialize it.
                isolate.bootstrapper().initialize_lazy_part_of_context(native_context, index);
                maybe_realm_constructor = direct_handle_tagged::<Object, _, Handle<Object>>(
                    native_context.get_no_cell(index as i32),
                    isolate,
                );
            }
            let mut realm_constructor = <DirectHandle<Self>>::new();
            if !try_cast_direct_handle::<
                _,
                _,
                _,
                _,
                TaggedObject,
                CastTraitsImpl<Self>,
                CastTraitsJSFunction,
                CastTraitsJSFunction,
                (),
                _,
                _,
            >(maybe_realm_constructor, realm_constructor.p())
            {
                fatal!(c"Context does not have a constructor at index %d".p(), index as i32);
            }
            prototype = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(direct_handle_tagged(
                realm_constructor.prototype(),
                isolate,
            ));
        }
        // DCHECK_EQ(constructor_initial_map->constructor_or_back_pointer(), *constructor);
        MaybeHandle::from_handle(Map::get_derived_map(
            isolate,
            constructor_initial_map,
            cast::<JSReceiver, Object, _, _>(prototype),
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
        isolate: Ptr<Isolate>,
        constructor: DirectHandle<Self>,
        new_target: DirectHandle<JSReceiver>,
    ) -> MaybeDirectHandle<Map> {
        let maybe_map = MaybeDirectHandle::from_maybe_handle(Self::get_derived_map(isolate, constructor, new_target));
        let mut map = <DirectHandle<Map>>::new();
        if !maybe_map.to_handle(map.p()) {
            return MaybeDirectHandle::new();
        }
        let context = isolate.context().native_context();
        let mut ctor_index = typed_array_elements_kind_to_constructor_index(map.elements_kind());
        if new_target.deref().base.base.eq(context.get_no_cell(ctor_index).base) {
            ctor_index = typed_array_elements_kind_to_rab_gsab_ctor_index(map.elements_kind());
            return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<Map, _, Handle_2<Map>>(
                cast::<Map, Object, _, Tagged<Map>>(context.get_no_cell(ctor_index)),
                isolate,
            ));
        }
        // This only happens when subclassing TypedArrays. Create a new map with the
        // corresponding RAB / GSAB ElementsKind. Note: the map is not cached and
        // reused -> every array gets a unique map, making ICs slow.
        let rab_gsab_map = <DirectHandle<Map>>::from_handle(Map::copy(
            isolate,
            map,
            c"RAB / GSAB".p(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        rab_gsab_map.set_elements_kind(get_corresponding_rab_gsab_elements_kind(map.elements_kind()));
        MaybeDirectHandle::from_direct_handle(rab_gsab_map)
    }

    /// Like get_derived_map, but can be used for DataViews for retrieving / creating
    /// a map with a JS_RAB_GSAB_DATA_VIEW instance type.
    pub unsafe fn get_derived_rab_gsab_data_view_map(
        isolate: Ptr<Isolate>,
        new_target: DirectHandle<JSReceiver>,
    ) -> MaybeDirectHandle<Map> {
        let context = <DirectHandle<Context>>::with_object(
            <Tagged<Context>>::from_tagged(isolate.context().native_context()),
            isolate,
        );
        let constructor = <DirectHandle<Self>>::with_object(context.data_view_fun(), isolate);
        let maybe_map = MaybeDirectHandle::from_maybe_handle(Self::get_derived_map(isolate, constructor, new_target));
        let mut map = <DirectHandle<Map>>::new();
        if !maybe_map.to_handle(map.p()) {
            return MaybeDirectHandle::new();
        }
        if map.deref().base.base.eq(constructor.initial_map().base.base) {
            return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<Map, _, Handle_2<Map>>(
                cast::<Map, Map, _, Tagged<Map>>(context.js_rab_gsab_data_view_map()),
                isolate,
            ));
        }
        // This only happens when subclassing DataViews. Create a new map with the
        // JS_RAB_GSAB_DATA_VIEW instance type. Note: the map is not cached and
        // reused -> every data view gets a unique map, making ICs slow.
        let rab_gsab_map = <DirectHandle<Map>>::from_handle(Map::copy(
            isolate,
            map,
            c"RAB / GSAB".p(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        rab_gsab_map.set_instance_type(instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE);
        MaybeDirectHandle::from_direct_handle(rab_gsab_map)
    }

    /// If slack tracking is active, it computes instance size of the initial map
    /// with minimum permissible object slack.  If it is not active, it simply
    /// returns the initial map's instance size.
    pub unsafe fn compute_instance_size_with_min_slack(&self, isolate: Ptr<Isolate>) -> i32 {
        check!(self.has_initial_map(), c"has_initial_map()");
        if self.initial_map().is_inobject_slack_tracking_in_progress() {
            let slack = self.initial_map().compute_min_object_slack(isolate);
            return self.initial_map().instance_size_from_slack(slack);
        }
        self.initial_map().instance_size()
    }

    pub unsafe fn debug_name_c_str(&self) -> UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8> {
        self.shared().debug_name_c_str()
    }

    pub unsafe fn print_name(&self, out: Ptr<IOFILE>) {
        printf_io_file(out, c"%s".p(), rt::va!(rt::scoped(self.debug_name_c_str()).0.get()));
    }
}

pub unsafe fn use_fast_function_name_lookup(isolate: Ptr<Isolate>, map: Tagged<Map>) -> bool {
    // DCHECK(is_js_function_map(map));
    if map.number_of_own_descriptors() < JSFunction::MIN_DESCRIPTORS_FOR_FAST_BIND_AND_WRAP {
        return false;
    }
    // DCHECK(!map->is_dictionary_map());
    let mut value = TaggedHeapObject::new();
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let descriptors = map.instance_descriptors();
    let name_index = InternalIndex::new(JSFunction::NAME_DESCRIPTOR_INDEX as usize);
    if descriptors.get_key(name_index).base.base.ne(roots.name_string().base.base.base)
        || !descriptors.get_value(name_index).get_heap_object_if_strong_isolate::<{
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK
        }>(isolate, value.p())
    {
        return false;
    }
    is_accessor_info_heap_object(value)
}

impl JSFunction {
    /// The function's name if it is configured, otherwise shared function info
    /// debug name.
    pub unsafe fn get_debug_name(
        isolate: Ptr<Isolate>,
        function: DirectHandle<Self>,
        allow_allocation: AllowAllocation,
    ) -> DirectHandle<String> {
        // Below we use the same fast-path that we already established for
        // Function.prototype.bind(), where we avoid a slow "name" property
        // lookup if the DescriptorArray for the |function| still has the
        // "name" property at the original spot and that property is still
        // implemented via an AccessorInfo (which effectively means that
        // it must be the function_name_getter).
        if !use_fast_function_name_lookup(isolate, function.map()) {
            // Normally there should be an else case for the fast-path check
            // above, which should invoke JSFunction::GetName(), since that's
            // what the function_name_getter does, however get_data_property() has
            // never invoked accessors and thus always returned undefined for
            // JSFunction where the "name" property is untouched, so we retain
            // that exact behavior and go with SharedFunctionInfo::debug_name()
            // in case of the fast-path.
            let name = DirectHandle::<Object, Handle<Object>>::from_handle(JSReceiver::get_data_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_function(function),
                DirectHandle::from_handle_internalized_string(isolate.factory().name_string()),
                allow_allocation,
            ));
            if is_string(name.deref_object()) {
                return cast::<String, Object, _, _>(name);
            }
        }
        DirectHandle::from_handle(SharedFunctionInfo::debug_name(
            isolate,
            direct_handle_tagged(function.shared(), isolate),
            allow_allocation,
        ))
    }

    /// ES6 section 9.2.11 SetFunctionName
    /// Because of the way this abstract operation is used in the spec,
    /// it should never fail, but in practice it will fail if the generated
    /// function name's length exceeds String::MAX_LENGTH.
    pub unsafe fn set_name(
        isolate: Ptr<Isolate>,
        function: DirectHandle<Self>,
        name: DirectHandle<Name>,
        prefix: DirectHandle<String>,
    ) -> bool {
        let mut function_name = <DirectHandle<String>>::new();
        if !Name::to_function_name(isolate, name).to(function_name.p()) {
            return false;
        }
        if prefix.length() > 0 {
            rt::local!(builder = IncrementalStringBuilder::construct(isolate));
            builder.append_string_string(prefix);
            builder.append_character(b' ');
            builder.append_string_string(function_name);
            if !builder.finish(ShouldThrow::ThrowOnError).to(function_name.p()) {
                return false;
            }
        }
        if JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_direct_handle_js_function(function),
            DirectHandle::from_handle_internalized_string(isolate.factory().name_string()),
            DirectHandle::from_direct_handle(function_name),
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
    isolate: Ptr<Isolate>,
    shared_info: DirectHandle<SharedFunctionInfo>,
    should_throw: ShouldThrow,
) -> MaybeDirectHandle<String> {
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_c_string_literal::<10, 10>(Ptr::new(rt::literal(b"function \0")));
    builder.append_string_string(direct_handle_tagged(shared_info.name(), isolate));
    builder.append_c_string_literal::<21, 21>(Ptr::new(rt::literal(b"() { [native code] }\0")));
    builder.finish(should_throw)
}

impl JSFunction {
    /// The function's string representation implemented according to
    /// ES6 section 19.2.3.5 Function.prototype.toString ( ).
    pub unsafe fn to_string(
        isolate: Ptr<Isolate>,
        function: DirectHandle<Self>,
        should_throw: ShouldThrow,
    ) -> MaybeDirectHandle<String> {
        let shared_info = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), isolate);
        // Check if {function} should hide its source code.
        if !shared_info.is_user_java_script() {
            return native_code_function_source_string(isolate, shared_info, should_throw);
        }
        if is_class_constructor(shared_info.kind()) {
            // Check if we should print {function} as a class.
            let maybe_class_positions =
                DirectHandle::<Object, Handle<Object>>::from_handle(JSReceiver::get_data_property_isolate(
                    isolate,
                    DirectHandle::from_direct_handle_js_function(function),
                    DirectHandle::from_handle_symbol(isolate.factory().class_positions_symbol()),
                    AllowAllocation::new(true),
                ));
            if is_class_positions(maybe_class_positions.deref_object()) {
                let class_positions =
                    cast::<ClassPositions, Object, _, Tagged<ClassPositions>>(maybe_class_positions.deref_object());
                let start_position = class_positions.start();
                let end_position = class_positions.end();
                let script_source = Handle_2::with_object(
                    cast::<String, Union<String, Undefined>, _, Tagged<String>>(
                        cast::<Script, HeapObject, _, Tagged<Script>>(shared_info.script()).source(),
                    ),
                    isolate,
                );
                return MaybeDirectHandle::from_handle::<String, _>(isolate.factory().new_sub_string_handle(
                    script_source,
                    start_position as u32,
                    end_position as u32,
                ));
            }
        }
        // Check if we have source code for the {function}.
        if !shared_info.has_source_code() || shared_info.start_position() == shared_info.end_position() {
            return native_code_function_source_string(isolate, shared_info, should_throw);
        }
        if shared_info.function_token_position() == NO_SOURCE_POSITION {
            // If the function token position isn't valid, return [native code] to
            // ensure calling eval on the returned source code throws rather than
            // giving inconsistent call behaviour.
            isolate.count_usage(UseCounterFeature::FunctionTokenOffsetTooLongForToString);
            return native_code_function_source_string(isolate, shared_info, should_throw);
        }
        MaybeDirectHandle::from_handle::<String, _>(cast::<String, Object, _, Handle_2<String>>(
            SharedFunctionInfo::get_source_code_harmony(isolate, shared_info),
        ))
    }

    /// Calculate the instance size and in-object properties count.
    /// {calculate_expected_nof_properties} can trigger compilation.
    pub unsafe fn calculate_expected_nof_properties(isolate: Ptr<Isolate>, function: DirectHandle<Self>) -> i32 {
        let mut expected_nof_properties: i32 = 0;
        {
            rt::local!(
                iter = PrototypeIterator::construct(
                    isolate,
                    DirectHandle::from_direct_handle_js_function(function),
                    WhereToStart::StartAtReceiver,
                    WhereToEnd::END_AT_NULL
                )
            );
            while !iter.is_at_end() {
                let current = PrototypeIterator::get_current_with_iterator::<JSReceiver, Handle_2<JSReceiver>>(iter);
                if !is_js_function_heap_object(current.deref().base) {
                    break;
                }
                let func = cast::<Self, JSReceiver, _, DirectHandle<Self>>(current);
                // The super constructor should be compiled for the number of expected
                // properties to be available.
                let shared = <DirectHandle<SharedFunctionInfo>>::with_object(func.shared(), isolate);
                let mut is_compiled_scope = shared.is_compiled_scope_isolate(isolate);
                if is_compiled_scope.is_compiled()
                    || Compiler::compile(isolate, func, ClearExceptionFlag::CLEAR_EXCEPTION, is_compiled_scope.p())
                {
                    // DCHECK(shared->is_compiled());
                    let count = shared.expected_nof_properties() as i32;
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
                iter.advance();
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
        instance_size: Ptr<i32>,
        in_object_properties: Ptr<i32>,
    ) {
        // DCHECK_LE(static_cast<unsigned>(requested_embedder_fields), JSObject::kMaxEmbedderFields);
        let header_size = JSObject::get_header_size_instance_type(instance_type);
        requested_embedder_fields = requested_embedder_fields.wrapping_mul(EMBEDDER_DATA_SLOT_SIZE_IN_TAGGED_SLOTS);
        let max_nof_fields = JSObject::MAX_INSTANCE_SIZE.wrapping_sub(header_size) >> TAGGED_SIZE_LOG2;
        let _cmp = max_nof_fields <= JSObject::MAX_IN_OBJECT_PROPERTIES;
        rt::check!(_cmp, v8_fatal, c"max_nof_fields <= JSObject::kMaxInObjectProperties");
        check_le!(
            requested_embedder_fields as u32,
            max_nof_fields as u32,
            c"static_cast<unsigned>(requested_embedder_fields) <= static_cast<unsigned>(max_nof_fields)"
        );
        *in_object_properties.m() =
            requested_in_object_properties.min(max_nof_fields.wrapping_sub(requested_embedder_fields));
        *instance_size.m() =
            header_size.wrapping_add(requested_embedder_fields.wrapping_add(*in_object_properties) << TAGGED_SIZE_LOG2);
        check_eq!(
            *in_object_properties,
            ((*instance_size).wrapping_sub(header_size) >> TAGGED_SIZE_LOG2).wrapping_sub(requested_embedder_fields),
            c"*in_object_properties == ((*instance_size - header_size) >> kTaggedSizeLog2) - requested_embedder_fields"
        );
        check_le!(
            *instance_size as u32,
            JSObject::MAX_INSTANCE_SIZE as u32,
            c"static_cast<unsigned>(*instance_size) <= static_cast<unsigned>(JSObject::kMaxInstanceSize)"
        );
    }

    /// Unconditionally clear the type feedback vector, even those that we usually
    /// keep (e.g.: BinaryOp feedback).
    pub unsafe fn clear_all_type_feedback_info_for_testing(&self, isolate: Ptr<Isolate>) {
        self.reset_if_code_flushed(isolate, Ptr::to(&mut rt::scoped(OptionalFnFunction_4::from_nullopt_t(NULLOPT)).0));
        if self.has_feedback_vector() {
            let vector = self.feedback_vector();
            if vector.clear_all_slots_for_testing(isolate) {
                IC::on_feedback_changed_isolate(
                    isolate,
                    vector,
                    FeedbackSlot::invalid(),
                    c"ClearAllTypeFeedbackInfoForTesting".p(),
                );
            }
        }
        // Also zero any embedded-feedback bytes inside the BytecodeArray so tests
        // that rely on %ClearFunctionFeedback observe a truly reset feedback state.
        if self.shared().has_bytecode_array() {
            let bytecode_array = Handle_2::with_object(self.shared().get_bytecode_array_isolate(isolate), isolate);
            rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, 0));
            while !it.done() {
                'next: {
                    if !Bytecodes::is_embedded_feedback_bytecode(it.current_bytecode()) {
                        break 'next;
                    }
                    let operand_index: i32 = if Bytecodes::is_unary_op_with_embedded_feedback(it.current_bytecode()) {
                        UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX
                    } else {
                        EMBEDDED_FEEDBACK_OPERAND_INDEX
                    };
                    bytecode_array.set(
                        it.get_embedded_feedback_offset(operand_index)
                            .wrapping_add(HEAP_OBJECT_TAG)
                            .wrapping_sub(BytecodeArray::HEADER_SIZE),
                        UNINITIALIZED_EMBEDDED_FEEDBACK as u8,
                    );
                }
                it.advance();
            }
        }
        if self.shared().has_baseline_code() {
            self.shared().flush_baseline_code();
        }
        if self.active_tier_is_baseline(IsolateForSandbox::from_isolate(isolate)) {
            self.reset_tiering_requests(isolate);
            self.update_code(
                isolate,
                isolate.builtins().code_handle(builtin::InterpreterEntryTrampoline).deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/objects/js_function.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
