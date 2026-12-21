// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-test.cc

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::imports::{fflush, fileno, stderr, stdout};
use crate::include::v8_isolate;
use crate::include::v8_callbacks::{ModifyCodeGenerationFromStringsResult, NO_GC_CALLBACK_FLAGS};
use crate::include::v8_context::Context;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_internal::{
    ExternalPointerTag, FIRST_EXTERNAL_POINTER_TAG, LAST_EXTERNAL_POINTER_TAG, ManagedTypeId,
};
use crate::include::v8_isolate::{GarbageCollectionType, IsolatePriority};
use crate::include::v8_local_handle::{Local, LocalVector, MaybeLocal};
use crate::include::v8_maybe::{Maybe, New, just_copy, nothing};
use crate::include::v8_object::SideEffectType;
use crate::include::v8_primitive::Utf8Value;
use crate::include::v8_sandbox::{CppHeapPointerTag, cpp_heap_pointer_tag};
use crate::include::v8_script::{CachedData, CompilationDetails, NoCacheReason, ScriptCompiler};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::iomanip::{print___iom_t5, setprecision_2};
use crate::lib::ios::{dec_plain, hex_plain, ios_base};
use crate::lib::iterator::ne_ptr___wrap_iter;
use crate::lib::math::{isnan, isnan_f64};
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray, allocator, default_delete, make_shared, shared_ptr, unique_ptr,
};
use crate::lib::optional::{NULLOPT, OptionalFnFunction_4, optional_2};
use crate::lib::ostream::{flush_plain, ostream, print_str};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorSharedFunctionInfoTagged, vector};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::api::api::Utils;
use crate::src::base::abort_mode::controlled_crashes_are_harmless;
use crate::src::base::bounds::is_in_range;
use crate::src::base::flags::Flags;
use crate::src::base::iterator::reversed;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::numbers::double::uint64_to_double;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::{
    AllowAllocation, InitializedFlag, PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck,
};
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::vector::{Vector, vector_of};
use crate::src::codegen::bailout_reason::{AbortReason, BailoutReason, get_abort_reason};
use crate::src::codegen::compiler::{ClearExceptionFlag, Compiler, is_maglev_enabled, is_maglev_osr_enabled};
use crate::src::codegen::pending_optimization_table::ManualOptimizationTable;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationHint, AllocationSpace, AllocationType, BlockingBehavior, ConcurrencyMode, DeoptimizeKind,
    GarbageCollectionReason, HOLE_NAN_INT64, HOLE_NAN_LOWER32, HOLE_NAN_UPPER32, HeapObjectReferenceType, NativesFlag,
    NewJSObjectType, REPLMode, SYSTEM_POINTER_SIZE, ShouldThrow, TAGGED_SIZE, UNDEFINED_NAN_INT64,
};
use crate::src::copies::base::logging::cmp_ne_impl_string;
use crate::src::copies::lib::optional::{eq_value_code_kind, ne_value_code_kind};
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::debug::debug_evaluate::DebugEvaluate;
use crate::src::debug::debug_interface::EvaluateGlobalMode;
use crate::src::deoptimizer::deoptimize_reason::LazyDeoptimizeReason;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::diagnostics::code_tracer::CodeTracerScope;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{JavaScriptFrame, JavaScriptStackFrameIterator, MaglevFrame, UnoptimizedJSFrame};
use crate::src::execution::isolate::{
    Isolate, PrintStackMode, assign_return_failure_on_exception_5, maybe_return, return_result_or_failure_5,
};
use crate::src::execution::protectors::Protectors;
use crate::src::execution::tiering_manager::trace_manual_recompile;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::allocation_observer::PauseAllocationObserversScope;
use crate::src::heap::factory::JSFunctionBuilder;
use crate::src::heap::heap::{AlwaysAllocateScopeForTesting, Heap};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::new_spaces::SemiSpaceNewSpace;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::logging::code_events::{CodeTag, LogEventListener};
use crate::src::maglev::maglev::Maglev;
use crate::src::numbers::conversions::number_to_uint32;
use crate::src::objects::{contexts, objects};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bigint::BigIntBase;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{CastTraitsImpl, CastTraitsSmi, cast, trusted_cast, try_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TrustedFixedArray};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::{
    HeapObject, is_cons_string, is_cpp_gc_managed_base, is_internalized_string_heap_object, is_js_array,
    is_js_array_buffer, is_js_function, is_js_function_heap_object, is_js_object, is_js_regexp, is_js_weak_collection,
    is_map_heap_object, is_sliced_string_heap_object, is_string, is_string_heap_object, is_thin_string_heap_object,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_collection::JSWeakCollection;
use crate::src::objects::js_function::{BudgetModification, JSFunction};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_regexp::{AtomRegExpData, IrRegExpData, JSRegExp, RegExpData, RegExpDataType};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, TypeIdForManaged};
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{is_heap_object, is_number, is_object, is_smi_object};
use crate::src::objects::objects::{Brief, Object, WriteBarrierMode, print_brief};
use crate::src::objects::oddball::{Boolean, is_boolean};
use crate::src::objects::oddball_predicates::{is_true_object, is_undefined_object};
use crate::src::objects::property_details::NONE;
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, FlatContent, String, StringCharacterStream, ThinString};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_impl::{TaggedImpl, short_print};
use crate::src::objects::union::{MaybeObject, Number};
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::regexp::regexp::RegExp;
use crate::src::roots::roots::{ReadOnlyRoots, get_read_only_roots};
use crate::src::runtime::runtime::{DebugPrintValueType, G_NUM_ISOLATES_FOR_TESTING, optimization_status};
use crate::src::sandbox::bytecode_verifier::BytecodeVerifier;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::code_serializer::{AlignedCachedData, CodeSerializer, GuardedCodeCacheForTesting};
use crate::src::snapshot::snapshot::Snapshot;
use crate::src::utils::ostreams::{OFStream, StderrStream, StdoutStream};
use crate::src::utils::utils::{BytecodeOffset, printf, printf_io_file};
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::api::api::validate_callback_info_value, src::objects::heap_object::is_context_heap_object};

// This macro is mostly used instead of (D)CHECKs for functions exposed to
// fuzzers. TODO(353685107): consider being more permissive in functions using
// this. For example, for fuzzing we could probably allow excess arguments,
macro_rules! check_unless_fuzzing {
    ($condition:expr, $text:literal) => {
        if !$condition {
            if crate::src::flags::flags::V8_FLAGS.fuzzing.to_value() {
                return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                    crate::src::roots::roots::get_read_only_roots().undefined_value().base.base.base,
                );
            } else {
                crate::src::base::logging::v8_fatal(c"Check failed: %s.".p(), rt::va!($text.p()));
            }
        }
    };
}
pub(crate) use check_unless_fuzzing;

pub unsafe fn check_marked_for_manual_optimization(isolate: Ptr<Isolate>, function: Tagged<JSFunction>) -> bool {
    if !ManualOptimizationTable::is_marked_for_manual_optimization(isolate, function) {
        printf(c"Error: Function ".p(), rt::va!());
        short_print(function.base.base, *stdout.p());
        printf(c" should be prepared for optimization with %%PrepareFunctionForOptimization before  %%OptimizeFunctionOnNextCall / %%OptimizeMaglevOnNextCall".p(), rt::va!());
        return false;
    }
    true
}

pub unsafe fn runtime_clear_megamorphic_stub_cache(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_clear_megamorphic_stub_cache_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_clear_megamorphic_stub_cache_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.load_stub_cache().clear();
    isolate.store_stub_cache().clear();
    isolate.define_own_stub_cache().clear();
    isolate.has_stub_cache().clear();
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_construct_double(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_construct_double_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_construct_double_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // This isn't exposed to fuzzers so doesn't need to handle invalid arguments.
    // DCHECK_EQ(args.length(), 2);
    let hi = number_to_uint32(args.index(0));
    let lo = number_to_uint32(args.index(1));
    let result = ((hi as usize) << 32) | lo as usize;
    isolate.factory().new_number_young(uint64_to_double(result)).deref().base
}

pub unsafe fn runtime_string_is_flat(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_is_flat_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_is_flat_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(args.length(), 1);
    let s = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(s.is_flat()).base.base)
}

pub unsafe fn runtime_string_is_one_byte_representation(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_is_one_byte_representation_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_is_one_byte_representation_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    let s = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(s.is_one_byte_representation()).base.base)
}

pub unsafe fn runtime_construct_cons_string(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_construct_cons_string_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_construct_cons_string_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    check_unless_fuzzing!(is_string(args.index(1)), c"IsString(args[1])");
    let left = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let right = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(1));
    check_unless_fuzzing!(
        left.length().wrapping_add(right.length()) >= ConsString::MIN_LENGTH,
        c"left->length() + right->length() >= ConsString::kMinLength"
    );
    check_unless_fuzzing!(
        left.length().wrapping_add(right.length()) <= String::MAX_LENGTH,
        c"left->length() + right->length() <= String::kMaxLength"
    );
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .new_cons_string_left_direct_handle(left, right, AllocationType::Young)
            .to_handle_checked()
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_construct_sliced_string(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_construct_sliced_string_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_construct_sliced_string_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    check_unless_fuzzing!(is_smi_object(args.index(1)), c"IsSmi(args[1])");
    let string = args.at::<String, Handle_2<String>>(0);
    let index = args.smi_value_at(1) as u32;
    check_unless_fuzzing!(index < string.length(), c"index < string->length()");
    let sliced_string =
        <DirectHandle<String>>::from_handle(isolate.factory().new_sub_string_handle(string, index, string.length()));
    check_unless_fuzzing!(is_sliced_string_heap_object(sliced_string.deref().base), c"IsSlicedString(*sliced_string)");
    TaggedObject::from_tagged_impl(sliced_string.deref().base.base)
}

pub unsafe fn runtime_construct_internalized_string(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_construct_internalized_string_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_construct_internalized_string_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    let string = args.at::<String, Handle_2<String>>(0);
    let internalized = <DirectHandle<String>>::from_handle(isolate.factory().internalize_string_string(string));
    // The argument was either already an internalized string or it is now a thin
    // string to an internalized string.
    // For shared strings, one of the following happens:
    // 1) With `--shared-string-table` the string is inserted into the
    //    `StringForwardingTable` to reduce the overhead of repeated
    //    internalization.
    // 2) Without `--shared-string-table` the original string gets copied on each
    //    internalization inte the unshared heap and from there it needs to be
    //    internalized each time.
    // In either case, the input shared string does not change its shape on
    // internalization.
    check!(is_internalized_string_heap_object(string.deref().base) || (is_thin_string_heap_object(string.deref().base) && is_internalized_string_heap_object(cast::<ThinString, String, _, Tagged<ThinString>>(string.deref()).actual().base)) || HeapLayout::in_any_shared_space(string.deref().base) || isolate.is_executing_api_interrupt(), c"IsInternalizedString(*string) || (IsThinString(*string) && IsInternalizedString(Cast<ThinString>(*string)->actual())) || HeapLayout::InAnySharedSpace(*string) || isolate->is_executing_api_interrupt()");
    check!(is_internalized_string_heap_object(internalized.deref().base), c"IsInternalizedString(*internalized)");
    TaggedObject::from_tagged_impl(internalized.deref().base.base)
}

pub unsafe fn runtime_construct_thin_string(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_construct_thin_string_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_construct_thin_string_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    let mut string = args.at::<String, Handle_2<String>>(0);
    if is_thin_string_heap_object(string.deref().base) {
        return TaggedObject::from_tagged_impl(string.deref().base.base);
    }
    check_unless_fuzzing!(!isolate.is_executing_api_interrupt(), c"!isolate->is_executing_api_interrupt()");
    if !is_cons_string(string.deref().base) {
        check_unless_fuzzing!(string.length() >= ConsString::MIN_LENGTH, c"string->length() >= ConsString::kMinLength");
        // Allocate in old space to ensure it stays thin.
        string = isolate.factory().new_cons_string_string_2::<Isolate>(
            DirectHandle::from_handle_internalized_string(isolate.factory().empty_string()),
            DirectHandle::from_handle(string),
            string.length() as i32,
            string.is_one_byte_representation(),
            AllocationType::Old,
        );
    }
    check!(is_cons_string(string.deref().base), c"IsConsString(*string)");
    let internalized = <DirectHandle<String>>::from_handle(isolate.factory().internalize_string_string(string));
    let _cmp = cmp_ne_impl_string(internalized.deref(), string.deref());
    rt::check!(_cmp, v8_fatal, c"*internalized != *string");
    check!(is_thin_string_heap_object(string.deref().base), c"IsThinString(*string)");
    TaggedObject::from_tagged_impl(string.deref().base.base)
}

pub unsafe fn runtime_deoptimize_function(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_deoptimize_function_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_deoptimize_function_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let function_object = args.at::<Object, Handle<Object>>(0);
    check_unless_fuzzing!(is_js_function(function_object.deref_object()), c"IsJSFunction(*function_object)");
    let function = cast::<JSFunction, Object, _, Handle_2<JSFunction>>(function_object);
    if function.is_tiering_requested_or_in_progress(isolate) {
        if function.tiering_in_progress() {
            // Abort optimization so that calling deoptimize_function on a function
            // currently being optimized ends up with a non-optimized function.
            isolate.abort_concurrent_optimization(BlockingBehavior::Block);
        }
        function.reset_tiering_requests(isolate);
    }
    if function.has_attached_optimized_code(IsolateForSandbox::from_isolate(isolate)) {
        Deoptimizer::deoptimize_function(
            function.deref(),
            LazyDeoptimizeReason::Testing,
            function.code(IsolateForSandbox::from_isolate(isolate)),
        );
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_deoptimize_now(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_deoptimize_now_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_deoptimize_now_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut function = <DirectHandle<JSFunction>>::new();
    // Find the JavaScript function on the top of the stack.
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    if !it.done() {
        function = direct_handle_tagged::<JSFunction, _, Handle_2<JSFunction>>(it.frame().function(), isolate);
    }
    check_unless_fuzzing!(!function.is_null(), c"!function.is_null()");
    if it.frame().is_optimized() {
        Deoptimizer::deoptimize_function(function.deref(), LazyDeoptimizeReason::Testing, it.frame().lookup_code());
    }
    if function.has_attached_optimized_code(IsolateForSandbox::from_isolate(isolate)) {
        Deoptimizer::deoptimize_function(
            function.deref(),
            LazyDeoptimizeReason::Testing,
            function.code(IsolateForSandbox::from_isolate(isolate)),
        );
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_leak_hole(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_leak_hole_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_leak_hole_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(chromium:1445008): once we have multiple different hole values, we
    // could make this function take a number as argument and return the nth hole
    // value, or a random hole if the argument is undefined.
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).the_hole_value().base.base.base)
}

pub unsafe fn runtime_running_in_simulator(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_running_in_simulator_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_running_in_simulator_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base)
}

pub unsafe fn runtime_runtime_evaluate_repl(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_runtime_evaluate_repl_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_runtime_evaluate_repl_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    let source = args.at::<String, Handle_2<String>>(0);
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_5!(
        isolate,
        result.p(),
        DebugEvaluate::global(isolate, source, EvaluateGlobalMode::Default, REPLMode::Yes)
    );
    result.deref_object()
}

pub unsafe fn runtime_ics_are_enabled(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_ics_are_enabled_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_ics_are_enabled_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(V8_FLAGS.use_ic.to_value()).base.base)
}

pub unsafe fn runtime_is_concurrent_recompilation_supported(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_concurrent_recompilation_supported_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_concurrent_recompilation_supported_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(isolate.concurrent_recompilation_enabled()).base.base)
}

pub unsafe fn runtime_is_atomics_wait_allowed(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_atomics_wait_allowed_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_atomics_wait_allowed_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(isolate.allow_atomics_wait()).base.base)
}

pub unsafe fn can_optimize_function(
    target_kind: CodeKind,
    function: DirectHandle<JSFunction>,
    isolate: Ptr<Isolate>,
    is_compiled_scope: Ptr<IsCompiledScope>,
) -> bool {
    // The following conditions were lifted (in part) from the DCHECK inside
    // JSFunction::MarkForOptimization().

    // If function isn't compiled, compile it now.
    if !(is_compiled_scope.is_compiled()
        || Compiler::compile(isolate, function, ClearExceptionFlag::CLEAR_EXCEPTION, is_compiled_scope))
    {
        if V8_FLAGS.fuzzing.to_value() {
            return false;
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"is_compiled_scope->is_compiled() || Compiler::Compile(isolate, function, Compiler::CLEAR_EXCEPTION, is_compiled_scope)".p()));
        }
    }
    if matches!(target_kind, CodeKind::TURBOFAN_JS) && !V8_FLAGS.turbofan.to_value() {
        return false;
    }
    if matches!(target_kind, CodeKind::MAGLEV) && !is_maglev_enabled() {
        return false;
    }
    if function.shared().optimization_disabled(target_kind) {
        return false;
    }
    // If we're fuzzing, allow having not marked the function for manual
    // optimization (if the steps below succeed).
    if !V8_FLAGS.fuzzing.to_value() {
        check!(
            check_marked_for_manual_optimization(isolate, function.deref()),
            c"CheckMarkedForManualOptimization(isolate, *function)"
        );
    }
    if !(!function.is_compiled(IsolateForSandbox::from_isolate(isolate))
        || function.has_available_code_kind(IsolateForSandbox::from_isolate(isolate), CodeKind::INTERPRETED_FUNCTION))
    {
        if V8_FLAGS.fuzzing.to_value() {
            return false;
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"!function->is_compiled(isolate) || function->HasAvailableCodeKind(isolate, CodeKind::INTERPRETED_FUNCTION)".p()));
        }
    }
    if function.has_available_code_kind(IsolateForSandbox::from_isolate(isolate), target_kind)
        || function.has_available_higher_tier_code_than(IsolateForSandbox::from_isolate(isolate), target_kind)
    {
        // DCHECK(function->has_attached_optimized_code(isolate) || function->ChecksTieringState(isolate));
        return false;
    }
    true
}

pub unsafe fn optimize_function_on_next_call(
    args: Ptr<RuntimeArguments>,
    isolate: Ptr<Isolate>,
    target_kind: CodeKind,
) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1 || args.length() == 2, c"args.length() == 1 || args.length() == 2");
    let function_object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    check_unless_fuzzing!(is_js_function(function_object.deref_object()), c"IsJSFunction(*function_object)");
    let function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(function_object);
    let mut is_compiled_scope = function.shared().is_compiled_scope_isolate(isolate);
    if !can_optimize_function(target_kind, function, isolate, is_compiled_scope.p()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let mut concurrency_mode = ConcurrencyMode::Synchronous;
    if args.length() == 2 {
        let type_ = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
        check_unless_fuzzing!(is_string(type_.deref_object()), c"IsString(*type)");
        if cast::<String, Object, _, DirectHandle<String>>(type_).is_one_byte_equal_to(string_view::of(c"concurrent"))
            && isolate.concurrent_recompilation_enabled()
        {
            concurrency_mode = ConcurrencyMode::Concurrent;
        }
    }
    // This function may not have been lazily compiled yet, even though its shared
    // function has.
    if !function.is_compiled(IsolateForSandbox::from_isolate(isolate)) {
        // DCHECK(function->shared()->has_bytecode_array());
        let mut code = isolate.builtins().code_handle(builtin::InterpreterEntryTrampoline).deref();
        if function.shared().has_baseline_code() {
            code = function.shared().baseline_code(ACQUIRE_LOAD);
        }
        function.update_code(isolate, code, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
    trace_manual_recompile(function.deref(), target_kind, concurrency_mode);
    JSFunction::ensure_feedback_vector(isolate, function, is_compiled_scope.p());
    if ne_value_code_kind(
        Ptr::to(&mut function.get_active_tier(IsolateForSandbox::from_isolate(isolate))),
        target_kind.p(),
    ) {
        function.request_optimization(isolate, target_kind, concurrency_mode);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn ensure_compiled_and_feedback_vector(
    isolate: Ptr<Isolate>,
    function: DirectHandle<JSFunction>,
    is_compiled_scope: Ptr<IsCompiledScope>,
) -> bool {
    is_compiled_scope.assign_move(Ptr::to(&mut function.shared().is_compiled_scope_isolate(isolate)));
    // If function isn't compiled, compile it now.
    if !is_compiled_scope.is_compiled() {
        // Check function allows lazy compilation.
        // DCHECK(function->shared()->allows_lazy_compilation());
        if !Compiler::compile(isolate, function, ClearExceptionFlag::CLEAR_EXCEPTION, is_compiled_scope) {
            return false;
        }
    }
    // Ensure function has a feedback vector to hold type feedback for
    // optimization.
    if !function.shared().has_feedback_metadata() {
        return false;
    }
    JSFunction::ensure_feedback_vector(isolate, function, is_compiled_scope);
    true
}

pub unsafe fn runtime_compile_baseline(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_compile_baseline_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_compile_baseline_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let function_object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    check_unless_fuzzing!(is_js_function(function_object.deref_object()), c"IsJSFunction(*function_object)");
    let function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(function_object);
    let mut is_compiled_scope = function.shared().is_compiled_scope_isolate(isolate);
    check_unless_fuzzing!(function.shared().is_user_java_script(), c"function->shared()->IsUserJavaScript()");
    // First compile the bytecode, if we have to.
    check_unless_fuzzing!(is_compiled_scope.is_compiled() || Compiler::compile(isolate, function, ClearExceptionFlag::CLEAR_EXCEPTION, is_compiled_scope.p()), c"is_compiled_scope.is_compiled() || Compiler::Compile(isolate, function, Compiler::CLEAR_EXCEPTION, &is_compiled_scope)");
    check_unless_fuzzing!(
        Compiler::compile_baseline(isolate, function, ClearExceptionFlag::CLEAR_EXCEPTION, is_compiled_scope.p()),
        c"Compiler::CompileBaseline( isolate, function, Compiler::CLEAR_EXCEPTION, &is_compiled_scope)"
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

// TODO(v8:7700): Remove this function once we no longer need it to measure
// maglev compile times. For normal tierup, OptimizeMaglevOnNextCall should be
// used instead.

pub unsafe fn runtime_bench_maglev(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // TODO(v8:7700): Remove this function once we no longer need it to measure
    // maglev compile times. For normal tierup, OptimizeMaglevOnNextCall should be
    // used instead.

    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bench_maglev_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_bench_maglev_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(args.length(), 2);
    let function = args.at::<JSFunction, Handle_2<JSFunction>>(0);
    let count = args.smi_value_at(1);
    let timer = ElapsedTimer::new();
    timer.start();
    let code = <DirectHandle<Code>>::from_handle(
        Maglev::compile(isolate, function, BytecodeOffset::none()).to_handle_checked(),
    );
    for _ in 1..count {
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        Maglev::compile(isolate, function, BytecodeOffset::none());
    }
    printf(c"Maglev compile time: %g ms!\n".p(), rt::va!(timer.elapsed().in_milliseconds_f() / count as f64));
    function.update_optimized_code(isolate, code.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_bench_turbofan(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bench_turbofan_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_bench_turbofan_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(args.length(), 2);
    let function = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    let count = args.smi_value_at(1);
    let timer = ElapsedTimer::new();
    timer.start();
    Compiler::compile_optimized(isolate, function, ConcurrencyMode::Synchronous, CodeKind::TURBOFAN_JS);
    for _ in 1..count {
        Compiler::compile_optimized(isolate, function, ConcurrencyMode::Synchronous, CodeKind::TURBOFAN_JS);
    }
    let compile_time = timer.elapsed().in_milliseconds_f() / count as f64;
    isolate.factory().new_number_young(compile_time).deref().base
}

pub unsafe fn runtime_active_tier_is_ignition(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_active_tier_is_ignition_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_active_tier_is_ignition_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_function(args.index(0)), c"IsJSFunction(args[0])");
    let function = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    TaggedObject::from_tagged_impl(
        isolate
            .heap_mut()
            .to_boolean(function.active_tier_is_ignition(IsolateForSandbox::from_isolate(isolate)))
            .base
            .base,
    )
}

pub unsafe fn runtime_active_tier_is_sparkplug(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_active_tier_is_sparkplug_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_active_tier_is_sparkplug_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_function(args.index(0)), c"IsJSFunction(args[0])");
    let function = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    TaggedObject::from_tagged_impl(
        isolate
            .heap_mut()
            .to_boolean(function.active_tier_is_baseline(IsolateForSandbox::from_isolate(isolate)))
            .base
            .base,
    )
}

pub unsafe fn runtime_active_tier_is_maglev(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_active_tier_is_maglev_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_active_tier_is_maglev_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_function(args.index(0)), c"IsJSFunction(args[0])");
    let function = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    TaggedObject::from_tagged_impl(
        isolate
            .heap_mut()
            .to_boolean(function.active_tier_is_maglev(IsolateForSandbox::from_isolate(isolate)))
            .base
            .base,
    )
}

pub unsafe fn runtime_active_tier_is_turbofan(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_active_tier_is_turbofan_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_active_tier_is_turbofan_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_function(args.index(0)), c"IsJSFunction(args[0])");
    let function = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    TaggedObject::from_tagged_impl(
        isolate
            .heap_mut()
            .to_boolean(function.active_tier_is_turbofan(IsolateForSandbox::from_isolate(isolate)))
            .base
            .base,
    )
}

pub unsafe fn runtime_is_sparkplug_enabled(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_sparkplug_enabled_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_sparkplug_enabled_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(V8_FLAGS.sparkplug.to_value()).base.base)
}

pub unsafe fn runtime_is_maglev_enabled(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_maglev_enabled_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_maglev_enabled_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(is_maglev_enabled()).base.base)
}

pub unsafe fn runtime_is_turbofan_enabled(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_turbofan_enabled_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_turbofan_enabled_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(V8_FLAGS.turbofan.to_value()).base.base)
}

pub unsafe fn runtime_current_frame_is_turbofan(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_current_frame_is_turbofan_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_current_frame_is_turbofan_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(it.frame().is_turbofan()).base.base)
}

pub unsafe fn runtime_optimize_maglev_on_next_call(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_optimize_maglev_on_next_call_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_optimize_maglev_on_next_call_impl(
    mut args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    optimize_function_on_next_call(
        args.p(),
        isolate,
        if V8_FLAGS.optimize_maglev_optimizes_to_turbofan.to_value() {
            CodeKind::TURBOFAN_JS
        } else {
            CodeKind::MAGLEV
        },
    )
}

/// TODO(jgruber): Rename to OptimizeTurbofanOnNextCall.
pub unsafe fn runtime_optimize_function_on_next_call(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // TODO(jgruber): Rename to OptimizeTurbofanOnNextCall.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_optimize_function_on_next_call_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_optimize_function_on_next_call_impl(
    mut args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    optimize_function_on_next_call(
        args.p(),
        isolate,
        if V8_FLAGS.optimize_on_next_call_optimizes_to_maglev.to_value() {
            CodeKind::MAGLEV
        } else {
            CodeKind::TURBOFAN_JS
        },
    )
}

pub unsafe fn runtime_exhaust_interrupt_budget(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_exhaust_interrupt_budget_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_exhaust_interrupt_budget_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_function(args.index(0)), c"IsJSFunction(args[0])");
    let function = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    if !function.has_feedback_vector() {
        let mut is_compiled_scope = IsCompiledScope::new();
        check_unless_fuzzing!(
            ensure_compiled_and_feedback_vector(isolate, function, is_compiled_scope.p()),
            c"EnsureCompiledAndFeedbackVector(isolate, function, &is_compiled_scope)"
        );
    }
    check_unless_fuzzing!(function.has_feedback_vector(), c"function->has_feedback_vector()");
    check_unless_fuzzing!(function.shared().has_bytecode_array(), c"function->shared()->HasBytecodeArray()");
    function.set_interrupt_budget(isolate, BudgetModification::Reset, optional_2::new());
    function.raw_feedback_cell().set_interrupt_budget(0);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_ensure_feedback_vector_for_function(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_ensure_feedback_vector_for_function_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_ensure_feedback_vector_for_function_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_function(args.index(0)), c"IsJSFunction(args[0])");
    let function = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    if function.has_feedback_vector() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let mut is_compiled_scope = IsCompiledScope::new();
    ensure_compiled_and_feedback_vector(isolate, function, is_compiled_scope.p());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_prepare_function_for_optimization(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_prepare_function_for_optimization_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_prepare_function_for_optimization_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1 || args.length() == 2, c"args.length() == 1 || args.length() == 2");
    check_unless_fuzzing!(is_js_function(args.index(0)), c"IsJSFunction(args[0])");
    let function = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    let mut is_compiled_scope = IsCompiledScope::new();
    check_unless_fuzzing!(
        ensure_compiled_and_feedback_vector(isolate, function, is_compiled_scope.p()),
        c"EnsureCompiledAndFeedbackVector(isolate, function, &is_compiled_scope)"
    );
    // If optimization is disabled for the function, return without marking it for
    // manual optimization
    if function.shared().all_optimization_disabled() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // Hold onto the bytecode array between marking and optimization to ensure
    // it's not flushed.
    ManualOptimizationTable::mark_function_for_manual_optimization(isolate, function, is_compiled_scope.p());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn finalize_optimization(isolate: Ptr<Isolate>) {
    rt::dcheck!(isolate.concurrent_recompilation_enabled());
    isolate.wait_for_concurrent_optimization_jobs();
    isolate.optimizing_compile_dispatcher().install_optimized_functions();
    isolate.optimizing_compile_dispatcher().set_finalize(true);
    if isolate.maglev_concurrent_dispatcher().is_enabled() {
        isolate.maglev_concurrent_dispatcher().finalize_finished_jobs();
    }
}

pub unsafe fn offset_of_next_jump_loop(
    isolate: Ptr<Isolate>,
    bytecode_array: Handle_2<BytecodeArray>,
    current_offset: i32,
) -> BytecodeOffset {
    rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, current_offset));
    // First, look for a loop that contains the current bytecode offset.
    while !it.done() {
        'next: {
            if !matches!(it.current_bytecode(), Bytecode::JumpLoop) {
                break 'next;
            }
            if !is_in_range(current_offset, it.get_jump_target_offset(), it.current_offset()) {
                break 'next;
            }
            return BytecodeOffset::new(it.current_offset());
        }
        it.advance();
    }
    // Fall back to any loop after the current offset.
    it.set_offset(current_offset);
    while !it.done() {
        if matches!(it.current_bytecode(), Bytecode::JumpLoop) {
            return BytecodeOffset::new(it.current_offset());
        }
        it.advance();
    }
    BytecodeOffset::none()
}

pub unsafe fn runtime_optimize_osr(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_optimize_osr_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_optimize_osr_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut function = <DirectHandle<JSFunction>>::new();
    // The optional parameter determines the frame being targeted.
    let mut stack_depth: i32 = 0;
    if args.length() == 1 {
        check_unless_fuzzing!(is_smi_object(args.index(0)), c"IsSmi(args[0])");
        stack_depth = args.smi_value_at(0);
    }
    // Find the JavaScript function on the top of the stack.
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    while !it.done() && {
        let v = stack_depth;
        stack_depth = v.wrapping_sub(1);
        v
    } != 0
    {
        it.advance();
    }
    if !it.done() {
        if it.frame().is_turbofan() {
            if V8_FLAGS.trace_osr.to_value() {
                rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
                printf_io_file(
                    scope.file(),
                    c"[OSR - %%OptimizeOsr failed because the current function could not be found.]\n".p(),
                    rt::va!(),
                );
            }
            // This can happen if %OptimizeOsr is in inlined function.
            return TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
            );
        } else if it.frame().is_maglev() {
            function = MaglevFrame::cast(it.frame().cast()).get_innermost_function();
        } else {
            function = direct_handle_tagged::<JSFunction, _, Handle_2<JSFunction>>(it.frame().function(), isolate);
        }
    }
    check_unless_fuzzing!(!function.is_null(), c"!function.is_null()");
    if (!V8_FLAGS.turbofan.to_value() && !is_maglev_enabled())
        || (!V8_FLAGS.use_osr.to_value() && !is_maglev_osr_enabled())
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    check_unless_fuzzing!(
        function.shared().allows_lazy_compilation(),
        c"function->shared()->allows_lazy_compilation()"
    );
    check_unless_fuzzing!(
        !function.shared().all_optimization_disabled(),
        c"!function->shared()->all_optimization_disabled()"
    );
    if !V8_FLAGS.fuzzing.to_value()
        && !ManualOptimizationTable::is_marked_for_manual_optimization(isolate, function.deref())
    {
        printf(c"Warning: Function ".p(), rt::va!());
        short_print(function.deref().base.base, *stdout.p());
        printf(
            c" might have to be prepared for optimization with %%PrepareFunctionForOptimization before  %%OptimizeOsr"
                .p(),
            rt::va!(),
        );
    }
    if function.has_available_optimized_code(IsolateForSandbox::from_isolate(isolate))
        && (!function.code(IsolateForSandbox::from_isolate(isolate)).is_maglevved()
            || V8_FLAGS.osr_from_maglev.to_value() == 0)
    {
        // DCHECK(function->has_attached_optimized_code(isolate) || function->ChecksTieringState(isolate));
        // If function is already optimized, return.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    if !it.frame().is_unoptimized() && (!it.frame().is_maglev() || V8_FLAGS.osr_from_maglev.to_value() == 0) {
        // Nothing to be done.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let mut is_compiled_scope = function.shared().is_compiled_scope_isolate(isolate);
    JSFunction::ensure_feedback_vector(isolate, function, is_compiled_scope.p());
    isolate.tiering_manager().request_osr_at_next_opportunity(function.deref());
    // If concurrent OSR is enabled, the testing workflow is a bit tricky. We
    // must guarantee that the next JumpLoop installs the finished OSR'd code
    // object, but we still want to exercise concurrent code paths. To do so,
    // we attempt to find the next JumpLoop, start an OSR job for it now, and
    // immediately force finalization.
    // If this succeeds and we correctly match up the next JumpLoop, once we
    // reach the JumpLoop we'll hit the OSR cache and install the generated code.
    // If not (e.g. because we enter a nested loop first), the next JumpLoop will
    // see the cached OSR code with a mismatched offset, and trigger
    // non-concurrent OSR compilation and installation.
    // To tier up from Maglev to TF we always do this, because the non-concurrent
    // recompilation in `compile_optimized_osr_from_maglev` is broken. See the comment
    // in `runtime-compiler.cc`.
    let concurrent_osr = isolate.concurrent_recompilation_enabled() && V8_FLAGS.concurrent_osr.to_value();
    let mut is_maglev = false;
    if it.frame().is_maglev() || concurrent_osr {
        let osr_offset: BytecodeOffset;
        if it.frame().is_unoptimized() {
            let frame = UnoptimizedJSFrame::cast_mut(it.frame().cast());
            let bytecode_array = Handle_2::with_object(frame.get_bytecode_array(), isolate);
            let current_offset = frame.get_bytecode_offset();
            osr_offset = offset_of_next_jump_loop(isolate, bytecode_array, current_offset);
        } else {
            let frame = MaglevFrame::cast(it.frame().cast());
            let bytecode_array = Handle_2::with_object(function.shared().get_bytecode_array_isolate(isolate), isolate);
            let current_offset = frame.get_bytecode_offset_for_osr();
            osr_offset = offset_of_next_jump_loop(
                isolate,
                bytecode_array,
                if current_offset.is_none() { 0 } else { current_offset.to_int() },
            );
            is_maglev = true;
        }
        if osr_offset.is_none() {
            // The loop may have been elided by bytecode generation (e.g. for
            // patterns such as `do { ... } while (false);` or we are in an inlined
            // constructor stub.
            return TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
            );
        }
        // Finalize first to ensure all pending tasks are done (since we can't
        // queue more than one OSR job for each function).
        if concurrent_osr {
            finalize_optimization(isolate);
        }
        // Queue the job.
        Compiler::compile_optimized_osr(
            isolate,
            function,
            osr_offset,
            if concurrent_osr { ConcurrencyMode::Concurrent } else { ConcurrencyMode::Synchronous },
            if is_maglev_osr_enabled() && !it.frame().is_maglev() { CodeKind::MAGLEV } else { CodeKind::TURBOFAN_JS },
        );
        // Finalize again to finish the queued job. The next call into
        // Runtime::CompileOptimizedOSR will pick up the cached InstructionStream
        // object.
        if concurrent_osr {
            finalize_optimization(isolate);
        }
        if is_maglev {
            // Maglev ignores the maybe_has_optimized_osr_code flag, thus we also need
            // to set a maximum urgency.
            function.feedback_vector().set_osr_urgency(FeedbackVector::MAX_OSR_URGENCY);
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_baseline_osr(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_baseline_osr_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_baseline_osr_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Find the JavaScript function on the top of the stack.
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    let function = <DirectHandle<JSFunction>>::with_object(it.frame().function(), isolate);
    check_unless_fuzzing!(!function.is_null(), c"!function.is_null()");
    if !V8_FLAGS.sparkplug.to_value() || !V8_FLAGS.use_osr.to_value() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    if !it.frame().is_unoptimized() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let mut is_compiled_scope = function.shared().is_compiled_scope_isolate(isolate);
    Compiler::compile_baseline(isolate, function, ClearExceptionFlag::CLEAR_EXCEPTION, is_compiled_scope.p());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_disable_eager_inlining(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_disable_eager_inlining_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_disable_eager_inlining_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let function_object = args.at::<Object, Handle<Object>>(0);
    check_unless_fuzzing!(is_js_function(function_object.deref_object()), c"IsJSFunction(*function_object)");
    let function = cast::<JSFunction, Object, _, Handle_2<JSFunction>>(function_object);
    ManualOptimizationTable::mark_function_for_disabled_eager_inlining(isolate, DirectHandle::from_handle(function));
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_never_optimize_function(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_never_optimize_function_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_never_optimize_function_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let function_object = args.at::<Object, Handle<Object>>(0);
    check_unless_fuzzing!(is_js_function(function_object.deref_object()), c"IsJSFunction(*function_object)");
    let function = cast::<JSFunction, Object, _, Handle_2<JSFunction>>(function_object);
    let sfi = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), isolate);
    check_unless_fuzzing!(
        !sfi.has_wasm_function_data(IsolateForSandbox::from_isolate(isolate)),
        c"!sfi->HasWasmFunctionData(isolate)"
    );
    let code_kind = sfi.abstract_code(isolate).kind();
    match code_kind {
        CodeKind::INTERPRETED_FUNCTION => {}
        CodeKind::BUILTIN => {
            // SFIs for builtin functions are in RO space and thus we cannot set
            // the never-optimize bit. But such SFIs cannot be optimized anyways.
            check_unless_fuzzing!(
                !HeapLayout::in_read_only_space(sfi.deref().base),
                c"!HeapLayout::InReadOnlySpace(*sfi)"
            );
        }
        _ => {
            check_unless_fuzzing!(false, c"false");
        }
    }
    // Make sure to finish compilation if there is a parallel lazy compilation in
    // progress, to make sure that the compilation finalization doesn't clobber
    // the SharedFunctionInfo's disable_optimization field.
    if !isolate.lazy_compile_dispatcher().is_null() && isolate.lazy_compile_dispatcher().is_enqueued(sfi) {
        isolate.lazy_compile_dispatcher().finish_now(sfi);
    }
    sfi.disable_optimization(isolate, BailoutReason::NeverOptimize);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_get_optimization_status(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_optimization_status_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_optimization_status_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(args.length(), 1);
    let mut status: i32 = 0;
    if V8_FLAGS.lite_mode.to_value() || V8_FLAGS.jitless.to_value() || !true {
        // These modes cannot optimize. Unit tests should handle these the same
        // way.
        status |= optimization_status::LITE_MODE;
    }
    if !isolate.use_optimizer() {
        status |= optimization_status::NEVER_OPTIMIZE;
    }
    if V8_FLAGS.deopt_every_n_times.to_value() != 0
        || V8_FLAGS.stress_flush_code.to_value()
        || V8_FLAGS.gc_interval.to_value() > 0
        || V8_FLAGS.random_gc_interval.to_value() > 0
    {
        status |= optimization_status::MAYBE_DEOPTED;
    }
    if V8_FLAGS.optimize_on_next_call_optimizes_to_maglev.to_value() {
        status |= optimization_status::OPTIMIZE_ON_NEXT_CALL_OPTIMIZES_TO_MAGLEV;
    }
    if V8_FLAGS.optimize_maglev_optimizes_to_turbofan.to_value() {
        status |= optimization_status::OPTIMIZE_MAGLEV_OPTIMIZES_TO_TURBOFAN;
    }
    let function_object = args.at::<Object, Handle<Object>>(0);
    if is_undefined_object(function_object.deref_object()) {
        return TaggedObject::from_tagged_impl(Smi::from_int(status).base);
    }
    check_unless_fuzzing!(is_js_function(function_object.deref_object()), c"IsJSFunction(*function_object)");
    let function = cast::<JSFunction, Object, _, Handle_2<JSFunction>>(function_object);
    status |= optimization_status::IS_FUNCTION;
    if function.has_feedback_vector() {
        if function.tiering_in_progress() {
            status |= optimization_status::OPTIMIZING_CONCURRENTLY;
        } else if eq_value_code_kind(
            Ptr::to(&mut function.get_requested_optimization_if_any(isolate, ConcurrencyMode::Concurrent)),
            Ptr::to(&mut CodeKind::MAGLEV),
        ) {
            status |= optimization_status::MARKED_FOR_CONCURRENT_MAGLEV_OPTIMIZATION;
        } else if eq_value_code_kind(
            Ptr::to(&mut function.get_requested_optimization_if_any(isolate, ConcurrencyMode::Synchronous)),
            Ptr::to(&mut CodeKind::MAGLEV),
        ) {
            status |= optimization_status::MARKED_FOR_MAGLEV_OPTIMIZATION;
        } else if eq_value_code_kind(
            Ptr::to(&mut function.get_requested_optimization_if_any(isolate, ConcurrencyMode::Concurrent)),
            Ptr::to(&mut CodeKind::TURBOFAN_JS),
        ) {
            status |= optimization_status::MARKED_FOR_CONCURRENT_OPTIMIZATION;
        } else if eq_value_code_kind(
            Ptr::to(&mut function.get_requested_optimization_if_any(isolate, ConcurrencyMode::Synchronous)),
            Ptr::to(&mut CodeKind::TURBOFAN_JS),
        ) {
            status |= optimization_status::MARKED_FOR_OPTIMIZATION;
        }
    }
    if function.has_attached_optimized_code(IsolateForSandbox::from_isolate(isolate)) {
        let code = function.code(IsolateForSandbox::from_isolate(isolate));
        if code.marked_for_deoptimization() {
            status |= optimization_status::MARKED_FOR_DEOPTIMIZATION;
        } else {
            status |= optimization_status::OPTIMIZED;
        }
        if code.is_maglevved() {
            status |= optimization_status::MAGLEVVED;
        } else if code.is_turbofanned() {
            status |= optimization_status::TURBO_FANNED;
        }
    }
    if function.has_attached_code_kind(IsolateForSandbox::from_isolate(isolate), CodeKind::BASELINE) {
        status |= optimization_status::BASELINE;
    }
    if function.active_tier_is_ignition(IsolateForSandbox::from_isolate(isolate)) {
        status |= optimization_status::INTERPRETED;
    }
    if !function.is_compiled(IsolateForSandbox::from_isolate(isolate)) {
        status |= optimization_status::IS_LAZY;
    }
    // Additionally, detect activations of this frame on the stack, and report the
    // status of the topmost frame.
    let mut frame: Ptr<JavaScriptFrame> = Ptr::null();
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    while !it.done() {
        if it.frame().function().base.base.eq(function.deref().base.base) {
            frame = it.frame();
            break;
        }
        it.advance();
    }
    if !frame.is_null() {
        status |= optimization_status::IS_EXECUTING;
        if frame.is_turbofan() {
            status |= optimization_status::TOPMOST_FRAME_IS_TURBO_FANNED;
        } else if frame.is_interpreted() {
            status |= optimization_status::TOPMOST_FRAME_IS_INTERPRETED;
        } else if frame.is_baseline() {
            status |= optimization_status::TOPMOST_FRAME_IS_BASELINE;
        } else if frame.is_maglev() {
            status |= optimization_status::TOPMOST_FRAME_IS_MAGLEV;
        }
    }
    TaggedObject::from_tagged_impl(Smi::from_int(status).base)
}

pub unsafe fn runtime_get_function_for_current_frame(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_function_for_current_frame_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_function_for_current_frame_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // This isn't exposed to fuzzers so doesn't need to handle invalid arguments.
    // DCHECK_EQ(args.length(), 0);
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    rt::dcheck!(!it.done());
    TaggedObject::from_tagged_impl(it.frame().function().base.base)
}

pub unsafe fn runtime_disable_optimization_finalization(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_disable_optimization_finalization_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_disable_optimization_finalization_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    if isolate.concurrent_recompilation_enabled() {
        isolate.optimizing_compile_dispatcher().wait_until_compilation_jobs_done();
        isolate.optimizing_compile_dispatcher().install_optimized_functions();
        isolate.stack_guard().clear_install_code();
        isolate.optimizing_compile_dispatcher().set_finalize(false);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wait_for_background_optimization(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wait_for_background_optimization_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wait_for_background_optimization_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    isolate.wait_for_concurrent_optimization_jobs();
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_finalize_optimization(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_finalize_optimization_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_finalize_optimization_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if isolate.concurrent_recompilation_enabled() {
        finalize_optimization(isolate);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_force_flush(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_force_flush_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_force_flush_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let function_object = args.at::<Object, Handle<Object>>(0);
    check_unless_fuzzing!(is_js_function(function_object.deref_object()), c"IsJSFunction(*function_object)");
    let function = cast::<JSFunction, Object, _, Handle_2<JSFunction>>(function_object);
    let sfi = function.shared();
    // Don't try to flush functions that cannot be flushed.
    check_unless_fuzzing!(sfi.can_discard_compiled(Ptr::null()), c"sfi->CanDiscardCompiled()");
    // Don't flush functions that are active on the stack.
    {
        rt::local!(frame_it = JavaScriptStackFrameIterator::construct(isolate));
        while !frame_it.done() {
            {
                rt::scoped!(VectorSharedFunctionInfoTagged, infos = VectorSharedFunctionInfoTagged::new());
                frame_it.frame().dyn_get_functions(infos.p());
                let range = reversed(infos.p());
                let begin = range.begin_2();
                let end = range.end_2();
                while ne_ptr___wrap_iter(begin, end) {
                    let info = *begin.deref();
                    check_unless_fuzzing!(info.base.base.ne(sfi.base.base), c"info != sfi");
                    begin.inc();
                }
            }
            frame_it.advance();
        }
    }
    SharedFunctionInfo::discard_compiled(isolate, direct_handle_tagged(sfi, isolate));
    function.reset_if_code_flushed(isolate, Ptr::to(&mut rt::scoped(OptionalFnFunction_4::from_nullopt_t(NULLOPT)).0));
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn return_null(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::dcheck!(validate_callback_info_value(info));
    Ptr::to(&mut info.get_return_value()).set_null();
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn return_null_plain(p0: *const FunctionCallbackInfo<Value>) { return_null(Ptr::new(p0)) }

pub unsafe fn runtime_get_undetectable(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_undetectable_impl(args, isolate).ptr()
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn runtime_get_undetectable_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
    let desc = ObjectTemplate::make(v8_isolate, Local::new());
    desc.mark_as_undetectable();
    desc.set_call_as_function_handler(Some(return_null_plain), Local::new());
    let obj = Ptr::to(&mut desc.new_instance(v8_isolate.get_current_context())).to_local_checked();
    TaggedObject::from_tagged_impl(Utils::open_direct_handle_object(obj.deref()).deref().base.base)
}

/// Does globalThis[target_function_name](...args).
pub unsafe fn call_as_function(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::dcheck!(validate_callback_info_value(info));
    let isolate = info.get_isolate();
    let context = isolate.get_current_context();
    let global = context.global();
    let target_function_name = info.data_v2().as_value().as_string();
    let mut result = Local::<Value>::new();
    if !global.get(context, Local::from_local(target_function_name)).to_local(result.p()) {
        return;
    }
    if !result.is_function() {
        isolate.throw_error::<32, 32>(Ptr::new(rt::literal(b"Target function is not callable\0")));
        return;
    }
    let target = result.as_function();
    let argc = info.length();
    rt::scoped!(LocalVector<Value>, args = LocalVector::<Value>::with_n(isolate, argc as usize));
    for i in 0..argc {
        *args.index(i as usize).m() = info.index(i);
    }
    let mut result = Local::<Value>::new();
    if !target.call(context, Local::from_local_object(info.this_()), argc, args.data()).to_local(result.p()) {
        return;
    }
    Ptr::to(&mut info.get_return_value()).set_local(result);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn call_as_function_plain(p0: *const FunctionCallbackInfo<Value>) { call_as_function(Ptr::new(p0)) }

pub unsafe fn runtime_get_abstract_module_source(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_abstract_module_source_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_abstract_module_source_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // This isn't exposed to fuzzers. Crash if the native context is been
    // modified.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let abstract_module_source_function = isolate.native_context().abstract_module_source_function();
    check!(
        is_js_function_heap_object(abstract_module_source_function.base),
        c"IsJSFunction(abstract_module_source_function)"
    );
    TaggedObject::from_tagged_impl(abstract_module_source_function.base.base)
}

/// Returns a callable object which redirects [[Call]] requests to
/// globalThis[target_function_name] function.
pub unsafe fn runtime_get_callable(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // Returns a callable object which redirects [[Call]] requests to
    // globalThis[target_function_name] function.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_callable_impl(args, isolate).ptr()
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn runtime_get_callable_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let target_function_name = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
    let t = FunctionTemplate::make(
        v8_isolate,
        None,
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    let instance_template = t.instance_template();
    instance_template.set_call_as_function_handler(
        Some(call_as_function_plain),
        Local::from_local(Utils::to_local_string(target_function_name)),
    );
    v8_isolate.get_current_context();
    let instance = Ptr::to(
        &mut Ptr::to(&mut t.get_function(v8_isolate.get_current_context()))
            .to_local_checked()
            .new_instance(v8_isolate.get_current_context()),
    )
    .to_local_checked();
    TaggedObject::from_tagged_impl(Utils::open_direct_handle_object(instance.deref()).deref().base.base)
}

pub unsafe fn runtime_clear_function_feedback(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_clear_function_feedback_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_clear_function_feedback_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // This isn't exposed to fuzzers so doesn't need to handle invalid arguments.
    // DCHECK_EQ(args.length(), 1);
    let function = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    function.clear_all_type_feedback_info_for_testing(isolate);
    // Typically tests use this function to start from scratch. Thus, we should
    // also clear tiering requests.
    function.reset_tiering_requests(isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_notify_context_disposed(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_notify_context_disposed_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_notify_context_disposed_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.heap_mut().notify_context_disposed(true);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_set_allocation_timeout(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_allocation_timeout_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_allocation_timeout_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 2 || args.length() == 3, c"args.length() == 2 || args.length() == 3");
    if !is_number(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsNumber(args[0])".p()));
        }
    }
    let mut interval: i32 = 0;
    if !Object::to_int32_object(args.index(0), interval.p()) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"Object::ToInt32(args[0], &interval)".p()));
        }
    }
    HeapAllocator::set_allocation_gc_interval(interval);
    if !is_number(args.index(1)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsNumber(args[1])".p()));
        }
    }
    let mut timeout: i32 = 0;
    if !Object::to_int32_object(args.index(1), timeout.p()) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"Object::ToInt32(args[1], &timeout)".p()));
        }
    }
    isolate.heap_mut().set_allocation_timeout(timeout);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_set_dispatch_table_gc_interval(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_dispatch_table_gc_interval_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_dispatch_table_gc_interval_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    if !is_number(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsNumber(args[0])".p()));
        }
    }
    let mut interval: i32 = 0;
    if !Object::to_int32_object(args.index(0), interval.p()) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"Object::ToInt32(args[0], &interval)".p()));
        }
    }
    isolate.heap_mut().set_dispatch_table_gc_interval(interval);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn fixed_array_len_from_size(size: i32) -> i32 {
    (size.wrapping_sub(FixedArray::offset_of_data_start_fixed_array()) / TAGGED_SIZE)
        .min(FixedArray::MAX_REGULAR_LENGTH)
}

pub unsafe fn fill_up_one_new_space_page(isolate: Ptr<Isolate>, heap: Ptr<Heap>, space: Ptr<SemiSpaceNewSpace>) {
    heap.free_main_thread_linear_allocation_areas();
    rt::object!(pause_observers = PauseAllocationObserversScope::construct(heap));
    while space.get_space_remaining_on_current_page_for_testing() > 0 {
        let mut space_remaining = space.get_space_remaining_on_current_page_for_testing();
        let length = fixed_array_len_from_size(space_remaining);
        if length > 0 {
            let padding = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
                length as u32,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            // DCHECK(heap->new_space()->Contains(*padding));
            space_remaining = space_remaining.wrapping_sub(padding.size());
        } else {
            // Not enough room to create another fixed array. Create a filler instead.
            space.fill_current_page_for_testing();
        }
        heap.free_main_thread_linear_allocation_areas();
    }
}

pub unsafe fn runtime_simulate_newspace_full(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_simulate_newspace_full_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_simulate_newspace_full_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if FlagValues::SINGLE_GENERATION.to_value() {
        printf(c"Warning: %%SimulateNewspaceFull does nothing in single-generation mode\n".p(), rt::va!());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap = isolate.heap_mut();
    heap.free_main_thread_linear_allocation_areas();
    let _always_allocate = rt::scoped(AlwaysAllocateScopeForTesting::new(heap));
    if V8_FLAGS.minor_ms.to_value() {
        if heap.minor_sweeping_in_progress() {
            heap.ensure_young_sweeping_completed();
        }
        let space = heap.paged_new_space().paged_space_mut();
        space.allocate_page_up_to_capacity_for_testing();
        space.reset_free_list();
    } else {
        let space = heap.semi_space_new_space();
        loop {
            fill_up_one_new_space_page(isolate, heap, space);
            if !space.add_fresh_page() {
                break;
            }
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_schedule_gc_in_stack_check(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_schedule_gc_in_stack_check_impl(args, isolate).ptr()
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn runtime_schedule_gc_in_stack_check_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    isolate.request_interrupt(
        Some(|isolate: *mut v8_isolate::Isolate, _: *mut rt::c_void| {
            let isolate = Ptr::new(isolate);
            isolate.request_garbage_collection_for_testing(GarbageCollectionType::FullGarbageCollection);
        }),
        Ptr::null(),
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_take_heap_snapshot(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_take_heap_snapshot_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_take_heap_snapshot_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if V8_FLAGS.fuzzing.to_value() {
        // We don't want to create snapshots in fuzzers.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    rt::scoped!(string, filename = string::with_value(c"heap.heapsnapshot".p(), rt::zeroed!(allocator<i8>)));
    if args.length() >= 1 {
        let _hs = rt::scoped(HandleScope::new(isolate));
        let filename_as_js_string = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
            buffer = filename_as_js_string.to_c_string(Ptr::null())
        );
        filename.assign_move(Ptr::to(&mut rt::scoped(string::with_value(buffer.get(), rt::zeroed!(allocator<i8>))).0));
    }
    let heap_profiler = isolate.heap_mut().heap_profiler();
    heap_profiler.take_snapshot_to_file(
        HeapProfiler::get_default_heap_snapshot_options_for_testing_usage(),
        Ptr::to(&mut rt::scoped(string::new_copy(filename.p())).0),
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn debug_print_impl(
    maybe_object: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    os: Ptr<ostream>,
) {
    if maybe_object.is_cleared_weak() {
        print_str(os, c"[weak cleared]".p());
    } else {
        let object = maybe_object.get_heap_object_or_smi();
        let weak = maybe_object.is_weak_weak();
        if weak {
            print_str(os, c"[weak] ".p());
        }
        // short_print is available in release mode. Print is not.
        print_brief(os, Ptr::to(&mut Brief::new(object.base)));
    }
    os.shl(Some(endl_plain));
}

pub unsafe fn runtime_debug_print(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_print_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_print_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() == 0 {
        // This runtime method has variable number of arguments, but if there is no
        // argument, undefined behavior may happen.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // This is exposed to tests / fuzzers; handle variable arguments gracefully.
    let p = rt::operator_new(size_of::<StdoutStream>()).cast::<StdoutStream>();
    p.construct();
    rt::scoped!(unique_ptr<ostream, default_delete<ostream>>, output_stream = unique_ptr::<ostream, default_delete<ostream>>::with_ptr(p.cast()));
    if args.length() >= 2 {
        // Args: object, stream.
        if is_smi_object(args.index(1)) {
            let output_int = cast::<Smi, Object, _, TaggedSmi>(args.index(1)).value();
            if output_int == fileno((*stderr.p()).raw()) {
                output_stream.reset::<(), (), (), ()>(
                    ({
                        let p_2 = rt::operator_new(size_of::<StderrStream>()).cast::<StderrStream>();
                        p_2.construct();
                        p_2
                    })
                    .cast(),
                );
            }
        }
    }
    let maybe_object =
        TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr(
            *args.address_of_arg_at(0),
        );
    debug_print_impl(maybe_object, output_stream.deref());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_debug_print_generic(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_print_generic_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_print_generic_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // Args are: prefix, value_format,
    //   smi:0, smi:0, smi:0, tagged            - if value_format is kTagged
    //   <bits 63-48>, <bits 47-32>, <bits 31-16>, <bits 15-0>,  - otherwise
    // stream.

    check_unless_fuzzing!(args.length() == 2 + 5, c"args.length() == 2 + kNum16BitChunks + 1");
    check_unless_fuzzing!(is_smi_object(args.index(1)), c"IsSmi(args[1])");
    let value_type = DebugPrintValueType::from_raw(cast::<Smi, Object, _, TaggedSmi>(args.index(1)).value() as u16);
    check_unless_fuzzing!(is_smi_object(args.index(6)), c"IsSmi(args[6])");
    let stream_int = cast::<Smi, Object, _, TaggedSmi>(args.index(6)).value();
    let output_stream: Ptr<IOFILE> = if stream_int == fileno((*stderr.p()).raw()) { *stderr.p() } else { *stdout.p() };
    if is_string(args.index(0)) {
        let prefix = cast::<String, Object, _, Tagged<String>>(args.index(0));
        rt::object!(stream = StringCharacterStream::construct(prefix, 0));
        while stream.has_more() {
            let character = stream.get_next();
            printf_io_file(output_stream, c"%c".p(), rt::va!(character as i32));
        }
    }
    let mut value: usize = 0;
    if !matches!(value_type, DebugPrintValueType::Tagged) {
        for i in 0..NUM16_BIT_CHUNKS {
            value <<= 16;
            check_unless_fuzzing!(is_smi_object(args.index(2 + i)), c"IsSmi(args[2 + i])");
            let chunk = cast::<Smi, Object, _, TaggedSmi>(args.index(2 + i)).value() as u32;
            // We encode 16 bit per chunk only!
            check_unless_fuzzing!((chunk & 0xFFFF0000) == 0, c"(chunk & 0xFFFF0000) == 0");
            value |= chunk as usize;
        }
    }
    match value_type {
        DebugPrintValueType::Word32 => {
            printf_io_file(output_stream, c"0x%x\n".p(), rt::va!(value as u32));
        }
        DebugPrintValueType::Word64 => {
            printf_io_file(output_stream, c"0x%lx\n".p(), rt::va!(value));
        }
        DebugPrintValueType::Float32 => {
            let f = bit_cast::<f32, _>(Ptr::to(&mut (value as u32)));
            if isnan(f) {
                printf_io_file(output_stream, c"%g (0x%x)\n".p(), rt::va!(f as f64, value as u32));
            } else {
                printf_io_file(output_stream, c"%.20g\n".p(), rt::va!(f as f64));
            }
        }
        DebugPrintValueType::Float64 => {
            let d = bit_cast::<f64, _>(value.p());
            if isnan_f64(d) {
                printf_io_file(output_stream, c"%g (0x%lx)\n".p(), rt::va!(d, value));
            } else {
                printf_io_file(output_stream, c"%.20g\n".p(), rt::va!(d));
            }
        }
        DebugPrintValueType::Tagged => {
            let tagged = args.index(5);
            check_unless_fuzzing!(is_heap_object(tagged), c"IsHeapObject(tagged)");
            if is_string(tagged) && !is_string(args.index(0)) {
                // We don't have a prefix and just print a string. In this case we don't
                // print the full JS object but just the text.
                let text = cast::<String, Object, _, Tagged<String>>(tagged);
                rt::object!(stream = StringCharacterStream::construct(text, 0));
                while stream.has_more() {
                    let character = stream.get_next();
                    printf_io_file(output_stream, c"%c".p(), rt::va!(character as i32));
                }
                printf_io_file(output_stream, c"\n".p(), rt::va!());
                fflush(output_stream.raw());
            } else {
                let maybe_object = TaggedUnion::<
                    MaybeObject,
                    TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
                >::from_tagged_object(tagged);
                rt::object!(fstream = OFStream::construct(output_stream));
                debug_print_impl(maybe_object, fstream.cast());
            }
        }
    }
    fflush(output_stream.raw());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub const NUM16_BIT_CHUNKS: i32 = 4;

pub unsafe fn runtime_debug_print_ptr(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_print_ptr_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_print_ptr_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // This isn't exposed to fuzzers so doesn't need to handle invalid arguments.
    // DCHECK_EQ(args.length(), 1);
    rt::object!(os = StdoutStream::construct());
    let maybe_object =
        TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr(
            *args.address_of_arg_at(0),
        );
    if !maybe_object.is_cleared_weak() {
        let object = maybe_object.get_heap_object_or_smi();
        let mut pointer: usize = 0;
        if Object::to_integer_index(object, pointer.p()) {
            let from_pointer =
                TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr(
                    pointer,
                );
            debug_print_impl(from_pointer, os.cast());
        }
    }
    // We don't allow the converted pointer to leak out to JavaScript.
    args.index(0)
}

pub unsafe fn runtime_debug_print_word(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_print_word_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_print_word_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // Args are: <bits 63-48>, <bits 47-32>, <bits 31-16>, <bits 15-0>, stream.
    check_unless_fuzzing!(
        args.length() == RUNTIME_DEBUG_PRINT_WORD_IMPL_NUM16_BIT_CHUNKS + 1,
        c"args.length() == kNum16BitChunks + 1"
    );
    let mut value: usize = 0;
    for i in 0..RUNTIME_DEBUG_PRINT_WORD_IMPL_NUM16_BIT_CHUNKS {
        value <<= 16;
        check_unless_fuzzing!(is_smi_object(args.index(i)), c"IsSmi(args[i])");
        let chunk = cast::<Smi, Object, _, TaggedSmi>(args.index(i)).value() as u32;
        // We encode 16 bit per chunk only!
        check_unless_fuzzing!((chunk & 0xFFFF0000) == 0, c"(chunk & 0xFFFF0000) == 0");
        value |= chunk as usize;
    }
    if !is_smi_object(args.index(4))
        || cast::<Smi, Object, _, TaggedSmi>(args.index(4)).value() == fileno((*stderr.p()).raw())
    {
        rt::object!(os = StderrStream::construct());
        print_str(os.cast(), c"0x".p())
            .shl_2(Some(hex_plain))
            .shl_usize(value)
            .shl_2(Some(dec_plain))
            .shl(Some(endl_plain));
    } else {
        rt::object!(os = StdoutStream::construct());
        print_str(os.cast(), c"0x".p())
            .shl_2(Some(hex_plain))
            .shl_usize(value)
            .shl_2(Some(dec_plain))
            .shl(Some(endl_plain));
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub const RUNTIME_DEBUG_PRINT_WORD_IMPL_NUM16_BIT_CHUNKS: i32 = 4;

pub unsafe fn runtime_debug_print_float(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_print_float_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_print_float_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // Args are: <bits 63-48>, <bits 47-32>, <bits 31-16>, <bits 15-0>, stream.
    check_unless_fuzzing!(
        args.length() == RUNTIME_DEBUG_PRINT_FLOAT_IMPL_NUM16_BIT_CHUNKS + 1,
        c"args.length() == kNum16BitChunks + 1"
    );
    let mut value: usize = 0;
    for i in 0..RUNTIME_DEBUG_PRINT_FLOAT_IMPL_NUM16_BIT_CHUNKS {
        value <<= 16;
        check_unless_fuzzing!(is_smi_object(args.index(i)), c"IsSmi(args[i])");
        let chunk = cast::<Smi, Object, _, TaggedSmi>(args.index(i)).value() as u32;
        // We encode 16 bit per chunk only!
        check_unless_fuzzing!((chunk & 0xFFFF0000) == 0, c"(chunk & 0xFFFF0000) == 0");
        value |= chunk as usize;
    }
    if !is_smi_object(args.index(4))
        || cast::<Smi, Object, _, TaggedSmi>(args.index(4)).value() == fileno((*stderr.p()).raw())
    {
        rt::object!(os = StderrStream::construct());
        let precision = rt::virtual_base::<StderrStream, ios_base>(os, -3).precision();
        let d = bit_cast::<f64, _>(value.p());
        print___iom_t5(os.cast(), setprecision_2(20)).shl_f64(d);
        if isnan_f64(d) {
            print_str(
                print_str(os.cast(), c" (0x".p()).shl_2(Some(hex_plain)).shl_usize(value).shl_2(Some(dec_plain)),
                c")".p(),
            );
        }
        os.cast::<ostream>().shl(Some(endl_plain));
        rt::virtual_base::<StderrStream, ios_base>(os, -3).precision_with_prec(precision);
    } else {
        rt::object!(os = StdoutStream::construct());
        let precision = rt::virtual_base::<StdoutStream, ios_base>(os, -3).precision();
        let d = bit_cast::<f64, _>(value.p());
        print___iom_t5(os.cast(), setprecision_2(20)).shl_f64(d);
        if isnan_f64(d) {
            print_str(
                print_str(os.cast(), c" (0x".p()).shl_2(Some(hex_plain)).shl_usize(value).shl_2(Some(dec_plain)),
                c")".p(),
            );
        }
        os.cast::<ostream>().shl(Some(endl_plain));
        rt::virtual_base::<StdoutStream, ios_base>(os, -3).precision_with_prec(precision);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub const RUNTIME_DEBUG_PRINT_FLOAT_IMPL_NUM16_BIT_CHUNKS: i32 = 4;

pub unsafe fn runtime_print_with_name_for_assert(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_print_with_name_for_assert_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_print_with_name_for_assert_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    let name = cast::<String, Object, _, Tagged<String>>(args.index(0));
    printf(c" * ".p(), rt::va!());
    rt::object!(stream = StringCharacterStream::construct(name, 0));
    while stream.has_more() {
        let character = stream.get_next();
        printf(c"%c".p(), rt::va!(character as i32));
    }
    printf(c": ".p(), rt::va!());
    objects::short_print(args.index(1), *stdout.p());
    printf(c"\n".p(), rt::va!());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_debug_trace(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_trace_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_trace_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    isolate.print_stack(*stdout.p(), PrintStackMode::PrintStackVerbose, AllowAllocation::new(true));
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_debug_trace_minimal(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_trace_minimal_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_trace_minimal_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    isolate.print_minimal_stack(*stdout.p());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

/// This will not allocate (flatten the string), but it may run
/// very slowly for very deeply nested ConsStrings.  For debugging use only.
pub unsafe fn runtime_global_print(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // This will not allocate (flatten the string), but it may run
    // very slowly for very deeply nested ConsStrings.  For debugging use only.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_global_print_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_global_print_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // This is exposed to tests / fuzzers; handle variable arguments gracefully.
    let mut output_stream = *stdout.p();
    if args.length() >= 2 {
        // Args: object, stream.
        if is_smi_object(args.index(1)) {
            let output_int = cast::<Smi, Object, _, TaggedSmi>(args.index(1)).value();
            if output_int == fileno((*stderr.p()).raw()) {
                output_stream = *stderr.p();
            }
        }
    }
    check_unless_fuzzing!(args.length() >= 1, c"args.length() >= 1");
    if !is_string(args.index(0)) {
        return args.index(0);
    }
    let string = cast::<String, Object, _, Tagged<String>>(args.index(0));
    rt::object!(stream = StringCharacterStream::construct(string, 0));
    while stream.has_more() {
        let character = stream.get_next();
        printf_io_file(output_stream, c"%c".p(), rt::va!(character as i32));
    }
    fflush(output_stream.raw());
    TaggedObject::from_tagged_impl(string.base.base)
}

pub unsafe fn runtime_system_break(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_system_break_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_system_break_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // The code below doesn't create handles, but when breaking here in GDB
    // having a handle scope might be useful.
    let _scope = rt::scoped(HandleScope::new(isolate));
    OS::debug_break();
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_set_force_slow_path(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_force_slow_path_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_force_slow_path_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let arg = args.index(0);
    if is_true_object(arg) {
        isolate.set_force_slow_path(true);
    } else {
        // This function is fuzzer exposed and as such we might not always have an
        // input that is_true or IsFalse. In these cases we assume that if !is_true
        // then it IsFalse when fuzzing.
        // DCHECK(IsFalse(arg) || v8_flags.fuzzing);
        isolate.set_force_slow_path(false);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_abort(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_abort_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_abort_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let message_id = args.smi_value_at(0);
    let message = get_abort_reason(AbortReason::from_raw(message_id as u8));
    OS::print_error(c"abort: %s\n".p(), rt::va!(message));
    isolate.print_stack(*stderr.p(), PrintStackMode::PrintStackVerbose, AllowAllocation::new(true));
    OS::abort()
}

pub unsafe fn runtime_abort_js(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_abort_js_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_abort_js_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let message = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    if V8_FLAGS.disable_abortjs.to_value() {
        OS::print_error(c"[disabled] abort: %s\n".p(), rt::va!(rt::scoped(message.to_c_string(Ptr::null())).0.get()));
        return TaggedObject::new();
    }
    OS::print_error(c"abort: %s\n".p(), rt::va!(rt::scoped(message.to_c_string(Ptr::null())).0.get()));
    isolate.print_stack(*stderr.p(), PrintStackMode::PrintStackVerbose, AllowAllocation::new(true));
    OS::abort()
}

pub unsafe fn runtime_abort_csa_dcheck(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_abort_csa_dcheck_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_abort_csa_dcheck_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let message = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    if controlled_crashes_are_harmless() {
        OS::print_error(c"Safely terminating process due to CSA check failure\n".p(), rt::va!());
        // Also prefix the error message (printed below). This has two purposes:
        // (1) it makes it clear that this error is deemed "safe" (2) it causes
        // fuzzers that pattern-match on stderr output to ignore these failures.
        OS::print_error(
            c"The following harmless failure was encountered: %s\n".p(),
            rt::va!(rt::scoped(message.to_c_string(Ptr::null())).0.get()),
        );
    } else {
        rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, message_str = message.to_c_string(Ptr::null()));
        OS::print_error(c"abort: CSA_DCHECK failed: %s\n\n".p(), rt::va!(message_str.get()));
        isolate.push_stack_trace_and_die(
            message_str.get(),
            Ptr::new(message.ptr() as *mut rt::c_void),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
        );
    }
    OS::abort()
}

pub unsafe fn runtime_disassemble_function(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_disassemble_function_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_disassemble_function_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_verify_get_js_builtin_state(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_verify_get_js_builtin_state_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_verify_get_js_builtin_state_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn stack_size(isolate: Ptr<Isolate>) -> i32 {
    let mut n: i32 = 0;
    {
        rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
        while !it.done() {
            n = n.wrapping_add(1);
            it.advance();
        }
    }
    n
}

pub unsafe fn print_indentation(stack_size: i32) {
    let max_display: i32 = 80;
    if stack_size <= max_display {
        printf(c"%4d:%*s".p(), rt::va!(stack_size, stack_size, Ptr::new(rt::EMPTY.as_ptr())));
    } else {
        printf(c"%4d:%*s".p(), rt::va!(stack_size, max_display, c"...".p()));
    }
}

pub unsafe fn runtime_trace_enter(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_trace_enter_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_trace_enter_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    print_indentation(stack_size(isolate));
    JavaScriptFrame::print_top(isolate, *stdout.p(), true, false);
    printf(c" {\n".p(), rt::va!());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_trace_exit(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_trace_exit_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_trace_exit_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let obj = args.index(0);
    print_indentation(stack_size(isolate));
    printf(c"} -> ".p(), rt::va!());
    objects::short_print(obj, *stdout.p());
    printf(c"\n".p(), rt::va!());
    // return TOS
    obj
}

pub unsafe fn runtime_have_same_map(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_have_same_map_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_have_same_map_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(!is_smi_object(args.index(0)), c"!IsSmi(args[0])");
    check_unless_fuzzing!(!is_smi_object(args.index(1)), c"!IsSmi(args[1])");
    let obj1 = cast::<HeapObject, Object, _, TaggedHeapObject>(args.index(0));
    let obj2 = cast::<HeapObject, Object, _, TaggedHeapObject>(args.index(1));
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(obj1.map().base.base.eq(obj2.map().base.base)).base.base,
    )
}

pub unsafe fn runtime_in_large_object_space(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_in_large_object_space_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_in_large_object_space_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_heap_object(args.index(0)), c"IsHeapObject(args[0])");
    let obj = cast::<HeapObject, Object, _, TaggedHeapObject>(args.index(0));
    TaggedObject::from_tagged_impl(
        isolate
            .heap_mut()
            .to_boolean(
                (!isolate.heap_mut().new_lo_space().is_null() && isolate.heap_mut().new_lo_space().contains(obj))
                    || isolate.heap_mut().code_lo_space().contains(obj)
                    || isolate.heap_mut().lo_space().contains(obj),
            )
            .base
            .base,
    )
}

pub unsafe fn runtime_has_elements_in_a_large_object_space(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_elements_in_a_large_object_space_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_elements_in_a_large_object_space_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_array(args.index(0)), c"IsJSArray(args[0])");
    let array = cast::<JSArray, Object, _, Tagged<JSArray>>(args.index(0));
    let elements = array.elements();
    TaggedObject::from_tagged_impl(
        isolate
            .heap_mut()
            .to_boolean(
                (!isolate.heap_mut().new_lo_space().is_null()
                    && isolate.heap_mut().new_lo_space().contains(elements.base))
                    || isolate.heap_mut().lo_space().contains(elements.base),
            )
            .base
            .base,
    )
}

pub unsafe fn runtime_has_cow_elements(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_cow_elements_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_cow_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_array(args.index(0)), c"IsJSArray(args[0])");
    let array = cast::<JSArray, Object, _, Tagged<JSArray>>(args.index(0));
    let elements = array.elements();
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(elements.is_cow_array()).base.base)
}

pub unsafe fn runtime_in_young_generation(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_in_young_generation_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_in_young_generation_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let obj = args.index(0);
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(HeapLayout::in_young_generation(obj)).base.base)
}

pub unsafe fn disallow_codegen_from_strings_callback(
    context: Local<Context>,
    source: Local<Value>,
    is_code_kind: bool,
) -> ModifyCodeGenerationFromStringsResult {
    ModifyCodeGenerationFromStringsResult { codegen_allowed: false, modified_source: MaybeLocal::new() }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn disallow_codegen_from_strings_callback_plain(
    p0: usize,
    p1: usize,
    p2: bool,
) -> ModifyCodeGenerationFromStringsResult {
    disallow_codegen_from_strings_callback(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn runtime_disallow_codegen_from_strings(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_disallow_codegen_from_strings_impl(args, isolate).ptr()
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn runtime_disallow_codegen_from_strings_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_boolean(args.index(0)), c"IsBoolean(args[0])");
    let flag = cast::<Boolean, Object, _, Tagged<Boolean>>(args.index(0)).to_bool(isolate);
    let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
    v8_isolate.set_modify_code_generation_from_strings_callback(if flag {
        Some(disallow_codegen_from_strings_callback_plain)
    } else {
        None
    });
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_regexp_has_bytecode(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_has_bytecode_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_has_bytecode_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(is_js_regexp(args.index(0)), c"IsJSRegExp(args[0])");
    check_unless_fuzzing!(is_boolean(args.index(1)), c"IsBoolean(args[1])");
    let regexp = args.at::<JSRegExp, Handle_2<JSRegExp>>(0);
    let is_latin1 = args.at::<Boolean, Handle_2<Boolean>>(1).to_bool(isolate);
    let mut result = false;
    if regexp.has_data() {
        let data = regexp.data(IsolateForSandbox::from_isolate(isolate));
        if matches!(data.type_tag(), RegExpDataType::IRREGEXP) {
            result = trusted_cast::<IrRegExpData, RegExpData, _, Tagged<IrRegExpData>>(data).has_bytecode(is_latin1);
        }
    }
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(result).base.base)
}

pub unsafe fn runtime_regexp_has_native_code(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_has_native_code_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_has_native_code_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(is_js_regexp(args.index(0)), c"IsJSRegExp(args[0])");
    check_unless_fuzzing!(is_boolean(args.index(1)), c"IsBoolean(args[1])");
    let regexp = args.at::<JSRegExp, Handle_2<JSRegExp>>(0);
    let is_latin1 = args.at::<Boolean, Handle_2<Boolean>>(1).to_bool(isolate);
    let mut result = false;
    if regexp.has_data() {
        let data = regexp.data(IsolateForSandbox::from_isolate(isolate));
        if matches!(data.type_tag(), RegExpDataType::IRREGEXP) {
            result = trusted_cast::<IrRegExpData, RegExpData, _, Tagged<IrRegExpData>>(data).has_code(is_latin1);
        } else if matches!(data.type_tag(), RegExpDataType::ATOM) {
            let atom_data = trusted_cast::<AtomRegExpData, RegExpData, _, Tagged<AtomRegExpData>>(data);
            result = atom_data.has_irregexp_data() && atom_data.irregexp_data().has_code(is_latin1);
        }
    }
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(result).base.base)
}

/// Returns true iff the regexp cannot match a string starting with |c|,
/// according to the quick-check filters.  Lets tests assert that a filter was
/// actually built, which exec results alone cannot show.
pub unsafe fn runtime_regexp_quick_check_rejects(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // Returns true iff the regexp cannot match a string starting with |c|,
    // according to the quick-check filters.  Lets tests assert that a filter was
    // actually built, which exec results alone cannot show.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_quick_check_rejects_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_quick_check_rejects_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(is_js_regexp(args.index(0)), c"IsJSRegExp(args[0])");
    check_unless_fuzzing!(is_string(args.index(1)), c"IsString(args[1])");
    let regexp = args.at::<JSRegExp, Handle_2<JSRegExp>>(0);
    let string = args.at::<String, Handle_2<String>>(1);
    check_unless_fuzzing!(string.length() == 1, c"string->length() == 1");
    if !regexp.has_data() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    let no_gc = DisallowGarbageCollection::new();
    rt::local!(FlatContent, mut content = string.get_flat_content(no_gc.p()));
    if !content.is_one_byte() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        isolate
            .heap_mut()
            .to_boolean(
                regexp
                    .data(IsolateForSandbox::from_isolate(isolate))
                    .quick_check_rejects(content.to_one_byte_vector(), 0),
            )
            .base
            .base,
    )
}

pub unsafe fn runtime_regexp_type_tag(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_type_tag_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_type_tag_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _shs = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_regexp(args.index(0)), c"IsJSRegExp(args[0])");
    let regexp = cast::<JSRegExp, Object, _, Tagged<JSRegExp>>(args.index(0));
    let type_str: Ptr<i8> = if regexp.has_data() {
        match regexp.data(IsolateForSandbox::from_isolate(isolate)).type_tag() {
            RegExpDataType::ATOM => c"ATOM".p(),
            RegExpDataType::IRREGEXP => c"IRREGEXP".p(),
            RegExpDataType::EXPERIMENTAL => c"EXPERIMENTAL".p(),
        }
    } else {
        c"NOT_COMPILED".p()
    };
    TaggedObject::from_tagged_impl(
        isolate.factory().new_string_from_ascii_checked(type_str, AllocationType::Young).deref().base.base,
    )
}

pub unsafe fn runtime_regexp_is_unmodified(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_is_unmodified_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_is_unmodified_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _shs = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_regexp(args.index(0)), c"IsJSRegExp(args[0])");
    let regexp = <DirectHandle<JSRegExp>>::from_handle(args.at::<JSRegExp, Handle_2<JSRegExp>>(0));
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(RegExp::is_unmodified_regexp(isolate, regexp)).base.base,
    )
}

pub unsafe fn runtime_has_fast_elements(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fast_elements_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_fast_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = args.at::<JSObject, Handle_2<JSObject>>(0);
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_fast_elements()).base.base)
}

pub unsafe fn runtime_has_smi_elements(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_smi_elements_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_smi_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = args.at::<JSObject, Handle_2<JSObject>>(0);
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_smi_elements()).base.base)
}

pub unsafe fn runtime_has_object_elements(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_object_elements_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_object_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = args.at::<JSObject, Handle_2<JSObject>>(0);
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_object_elements()).base.base)
}

pub unsafe fn runtime_has_smi_or_object_elements(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_smi_or_object_elements_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_smi_or_object_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = args.at::<JSObject, Handle_2<JSObject>>(0);
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_smi_or_object_elements()).base.base)
}

pub unsafe fn runtime_has_double_elements(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_double_elements_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_double_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = args.at::<JSObject, Handle_2<JSObject>>(0);
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_double_elements()).base.base)
}

pub unsafe fn runtime_has_holey_elements(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_holey_elements_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_holey_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = args.at::<JSObject, Handle_2<JSObject>>(0);
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_holey_elements()).base.base)
}

pub unsafe fn runtime_has_dictionary_elements(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_dictionary_elements_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_dictionary_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = args.at::<JSObject, Handle_2<JSObject>>(0);
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_dictionary_elements()).base.base)
}

pub unsafe fn runtime_has_packed_elements(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_packed_elements_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_packed_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = args.at::<JSObject, Handle_2<JSObject>>(0);
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_packed_elements()).base.base)
}

pub unsafe fn runtime_has_sloppy_arguments_elements(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_sloppy_arguments_elements_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_sloppy_arguments_elements_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = args.at::<JSObject, Handle_2<JSObject>>(0);
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_sloppy_arguments_elements()).base.base)
}

/// Properties test sitting with elements tests - not fooling anyone.
pub unsafe fn runtime_has_fast_properties(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // Properties test sitting with elements tests - not fooling anyone.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fast_properties_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_fast_properties_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // Properties test sitting with elements tests - not fooling anyone.
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = args.at::<JSObject, Handle_2<JSObject>>(0);
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_fast_properties()).base.base)
}

pub unsafe fn runtime_has_fixed_bigint64_elements(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_bigint64_elements_impl(args, isolate).ptr()
}

pub unsafe fn runtime_has_fixed_big_uint64_elements(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_big_uint64_elements_impl(args, isolate).ptr()
}

pub unsafe fn runtime_has_fixed_float16_elements(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_float16_elements_impl(args, isolate).ptr()
}

pub unsafe fn runtime_has_fixed_float32_elements(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_float32_elements_impl(args, isolate).ptr()
}

pub unsafe fn runtime_has_fixed_float64_elements(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_float64_elements_impl(args, isolate).ptr()
}

pub unsafe fn runtime_has_fixed_int16_elements(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_int16_elements_impl(args, isolate).ptr()
}

pub unsafe fn runtime_has_fixed_int32_elements(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_int32_elements_impl(args, isolate).ptr()
}

pub unsafe fn runtime_has_fixed_int8_elements(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_int8_elements_impl(args, isolate).ptr()
}

pub unsafe fn runtime_has_fixed_uint16_elements(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_uint16_elements_impl(args, isolate).ptr()
}

pub unsafe fn runtime_has_fixed_uint32_elements(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_uint32_elements_impl(args, isolate).ptr()
}

pub unsafe fn runtime_has_fixed_uint8_clamped_elements(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_uint8_clamped_elements_impl(args, isolate).ptr()
}

pub unsafe fn runtime_has_fixed_uint8_elements(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_uint8_elements_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_bigint64_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_fixed_bigint64_elements()).base.base)
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_big_uint64_elements_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_fixed_big_uint64_elements()).base.base)
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_float16_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_fixed_float16_elements()).base.base)
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_float32_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_fixed_float32_elements()).base.base)
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_float64_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_fixed_float64_elements()).base.base)
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_int16_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_fixed_int16_elements()).base.base)
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_int32_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_fixed_int32_elements()).base.base)
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_int8_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_fixed_int8_elements()).base.base)
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_uint16_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_fixed_uint16_elements()).base.base)
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_uint32_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_fixed_uint32_elements()).base.base)
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_uint8_clamped_elements_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_fixed_uint8_clamped_elements()).base.base)
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_uint8_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"args.length() == 1".p()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"IsJSObject(args[0])".p()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(obj.has_fixed_uint8_elements()).base.base)
}

pub unsafe fn runtime_is_concat_spreadable_protector(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_concat_spreadable_protector_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_concat_spreadable_protector_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(Protectors::is_is_concat_spreadable_lookup_chain_intact(isolate)).base.base,
    )
}

pub unsafe fn runtime_typed_array_species_protector(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_typed_array_species_protector_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_typed_array_species_protector_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(Protectors::is_typed_array_species_lookup_chain_intact(isolate)).base.base,
    )
}

pub unsafe fn runtime_regexp_species_protector(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_species_protector_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_species_protector_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(Protectors::is_regexp_species_lookup_chain_intact(isolate)).base.base,
    )
}

pub unsafe fn runtime_promise_species_protector(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_promise_species_protector_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_promise_species_protector_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(Protectors::is_promise_species_lookup_chain_intact(isolate)).base.base,
    )
}

pub unsafe fn runtime_array_species_protector(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_array_species_protector_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_array_species_protector_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(Protectors::is_array_species_lookup_chain_intact(isolate)).base.base,
    )
}

pub unsafe fn runtime_map_iterator_protector(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_map_iterator_protector_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_map_iterator_protector_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(Protectors::is_map_iterator_lookup_chain_intact(isolate)).base.base,
    )
}

pub unsafe fn runtime_set_iterator_protector(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_iterator_protector_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_iterator_protector_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(Protectors::is_set_iterator_lookup_chain_intact(isolate)).base.base,
    )
}

pub unsafe fn runtime_string_iterator_protector(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_iterator_protector_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_iterator_protector_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(Protectors::is_string_iterator_lookup_chain_intact(isolate)).base.base,
    )
}

pub unsafe fn runtime_array_iterator_protector(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_array_iterator_protector_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_array_iterator_protector_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(Protectors::is_array_iterator_lookup_chain_intact(isolate)).base.base,
    )
}

pub unsafe fn runtime_no_elements_protector(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_no_elements_protector_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_no_elements_protector_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(Protectors::is_no_elements_intact(isolate)).base.base)
}

pub unsafe fn runtime_string_wrapper_to_primitive_protector(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_wrapper_to_primitive_protector_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_wrapper_to_primitive_protector_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(Protectors::is_string_wrapper_to_primitive_intact(isolate)).base.base,
    )
}

/// For use by tests and fuzzers. It
///
/// 1. serializes a snapshot of the current isolate,
/// 2. deserializes the snapshot,
/// 3. and runs VerifyHeap on the resulting isolate.
///
/// The current isolate should not be modified by this call and can keep running
/// once it completes.
pub unsafe fn runtime_serialize_deserialize_now(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // For use by tests and fuzzers. It
    //
    // 1. serializes a snapshot of the current isolate,
    // 2. deserializes the snapshot,
    // 3. and runs VerifyHeap on the resulting isolate.
    //
    // The current isolate should not be modified by this call and can keep running
    // once it completes.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_serialize_deserialize_now_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_serialize_deserialize_now_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // TODO(353971258): This function is not currently exposed to fuzzers.
    // Investigate if it should be.
    let _scope = rt::scoped(HandleScope::new(isolate));
    Snapshot::serialize_deserialize_and_verify_for_testing(
        isolate,
        <DirectHandle<contexts::Context>>::from_handle_native_context(isolate.native_context()),
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_heap_object_verify(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_heap_object_verify_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_heap_object_verify_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _shs = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    check!(is_object(object.deref_object().base), c"IsObject(*object)");
    if is_heap_object(object.deref_object()) {
        check!(
            is_map_heap_object(cast::<HeapObject, Object, _, TaggedHeapObject>(object.deref_object()).map().base),
            c"IsMap(Cast<HeapObject>(*object)->map())"
        );
    } else {
        check!(is_smi_object(object.deref_object()), c"IsSmi(*object)");
    }
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(true).base.base)
}

pub unsafe fn runtime_complete_inobject_slack_tracking(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_complete_inobject_slack_tracking_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_complete_inobject_slack_tracking_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // TODO(353928347): This function is not currently exposed to fuzzers.
    // Investigate if it should be.
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_object(args.index(0)), c"IsJSObject(args[0])");
    let object = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    MapUpdater::complete_inobject_slack_tracking(isolate, object.map());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

/// Called from the %MajorGCForCompilerTesting intrinsic, this function triggers
/// a full (major) GC. Maglev and Turbofan/Turboshaft will recognize that it
/// doesn't have any side effects beyond triggering a GC, and it thus shouldn't
/// interfere too much with most optimizations (except a few like allocation
/// folding). If you need finer control over the GC, use the `gc()` function in
/// combination for --expose-gc, but optimizing compilers will treat that as a
/// generic runtime call with arbitrary side effects, which may impact various
/// optimizations.
pub unsafe fn runtime_major_gc_for_compiler_testing(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // Called from the %MajorGCForCompilerTesting intrinsic, this function triggers
    // a full (major) GC. Maglev and Turbofan/Turboshaft will recognize that it
    // doesn't have any side effects beyond triggering a GC, and it thus shouldn't
    // interfere too much with most optimizations (except a few like allocation
    // folding). If you need finer control over the GC, use the `gc()` function in
    // combination for --expose-gc, but optimizing compilers will treat that as a
    // generic runtime call with arbitrary side effects, which may impact various
    // optimizations.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_major_gc_for_compiler_testing_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_major_gc_for_compiler_testing_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(
        V8_FLAGS.allow_natives_syntax.to_value() || V8_FLAGS.allow_natives_for_differential_fuzzing.to_value(),
        c"v8_flags.allow_natives_syntax || v8_flags.allow_natives_for_differential_fuzzing"
    );
    check_unless_fuzzing!(args.length() == 0, c"args.length() == 0");
    isolate.heap_mut().collect_garbage(
        AllocationSpace::OLD_SPACE,
        GarbageCollectionReason::Testing,
        NO_GC_CALLBACK_FLAGS,
        PerformHeapLimitCheck::new(true),
        PerformIneffectiveMarkCompactCheck::new(true),
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_turbofan_static_assert(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_turbofan_static_assert_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_turbofan_static_assert_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // Always lowered to StaticAssert node in Turbofan, so we never get here in
    // compiled code.
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_assert_peeled(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_assert_peeled_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_assert_peeled_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // In Turbolev this is lowered to an AssertPeeled node that the loop peeler
    // removes when it peels the surrounding loop, so we never reach this in
    // compiled code once peeling fires.
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_assert_not_peeled(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_assert_not_peeled_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_assert_not_peeled_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // In Turbolev this is lowered to an AssertPeeled node that fails compilation
    // if the loop peeler peels the surrounding loop, so we never reach this in
    // compiled code unless the loop was (correctly) left unpeeled.
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_assert_escape_analysis_elided(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_assert_escape_analysis_elided_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_assert_escape_analysis_elided_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // Always removed during escape analysis in Turbolev, so we never get here in
    // compiled code (if it was elided). If it wasn't elided, we crash during
    // compile. In interpreter, we just return undefined.
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_is_being_interpreted(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_being_interpreted_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_being_interpreted_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // Always lowered to false in Turbofan, so we never get here in compiled code.
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base)
}

pub unsafe fn runtime_enable_code_logging_for_testing(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_enable_code_logging_for_testing_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_enable_code_logging_for_testing_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // The {NoopListener} currently does nothing on any callback, but reports
    // {true} on {is_listening_to_code_events()}. Feel free to add assertions to
    // any method to further test the code logging callbacks.
    if NOOP_LISTENER_GUARD.begin() {
        NOOP_LISTENER.p().construct();
        NOOP_LISTENER_GUARD.end();
    }
    get_wasm_engine().enable_code_logging(isolate);
    isolate.logger().add_listener(NOOP_LISTENER.p().get().cast());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

/// The {NoopListener} currently does nothing on any callback, but reports
/// {true} on {is_listening_to_code_events()}. Feel free to add assertions to
/// any method to further test the code logging callbacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoopListener {
    pub base: LogEventListener,
}

rt::derives!(NoopListener, base: LogEventListener);

impl NoopListener {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: LogEventListener::new() };
        this.vptr = Ptr::new(rt::table!(NOOP_LISTENER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogEventListener::destroy(self); }

    #[inline]
    pub unsafe fn code_create_event(&self, tag: CodeTag, code: DirectHandle<AbstractCode>, name: Ptr<i8>) {}

    #[inline]
    pub unsafe fn code_create_event_name(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<Name>,
    ) {
    }

    #[inline]
    pub unsafe fn code_create_event_shared_function_info(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<Name>,
    ) {
    }

    #[inline]
    pub unsafe fn code_create_event_shared_function_info_with_line(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<Name>,
        line: i32,
        column: i32,
    ) {
    }

    #[inline]
    pub unsafe fn code_create_event_wasm_code(
        &self,
        tag: CodeTag,
        code: Ptr<WasmCode>,
        name: Vector<i8>,
        source_url: string_view,
        code_offset: i32,
        script_id: i32,
    ) {
    }

    #[inline]
    pub unsafe fn callback_event(&self, name: DirectHandle<Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn getter_callback_event(&self, name: DirectHandle<Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn setter_callback_event(&self, name: DirectHandle<Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn regexp_code_create_event(
        &self,
        code: DirectHandle<AbstractCode>,
        source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
    ) {
    }

    #[inline]
    pub unsafe fn code_move_event(&self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {}

    #[inline]
    pub unsafe fn bytecode_move_event(&self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {}

    #[inline]
    pub unsafe fn shared_function_info_move_event(&self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn native_context_move_event(&self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn code_moving_gc_event(&self) {}

    #[inline]
    pub unsafe fn code_disable_opt_event(
        &self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }

    #[inline]
    pub unsafe fn code_deopt_event(
        &self,
        code: DirectHandle<Code>,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
    }

    #[inline]
    pub unsafe fn code_dependency_change_event(
        &self,
        code: Tagged<Code>,
        shared: Tagged<SharedFunctionInfo>,
        reason: Ptr<i8>,
    ) {
    }

    #[inline]
    pub unsafe fn weak_code_clear_event(&self) {}

    #[inline]
    pub unsafe fn is_listening_to_code_events(&self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoopListenerVtable {
    pub destroy: unsafe fn(*mut NoopListener),
    pub delete: unsafe fn(*mut NoopListener),
    pub code_create_event: unsafe fn(*mut NoopListener, u8, usize, *const i8),
    pub code_create_event_2: unsafe fn(*mut NoopListener, u8, usize, usize),
    pub code_create_event_3: unsafe fn(*mut NoopListener, u8, usize, usize, usize),
    pub code_create_event_4: unsafe fn(*mut NoopListener, u8, usize, usize, usize, i32, i32),
    pub code_create_event_5: unsafe fn(*mut NoopListener, u8, *const WasmCode, Vector<i8>, string_view, i32, i32),
    pub callback_event: unsafe fn(*mut NoopListener, usize, usize),
    pub getter_callback_event: unsafe fn(*mut NoopListener, usize, usize),
    pub setter_callback_event: unsafe fn(*mut NoopListener, usize, usize),
    pub regexp_code_create_event: unsafe fn(*mut NoopListener, usize, usize, u32),
    pub code_move_event: unsafe fn(*mut NoopListener, usize, usize),
    pub bytecode_move_event: unsafe fn(*mut NoopListener, usize, usize),
    pub shared_function_info_move_event: unsafe fn(*mut NoopListener, usize, usize),
    pub native_context_move_event: unsafe fn(*mut NoopListener, usize, usize),
    pub code_moving_gc_event: unsafe fn(*mut NoopListener),
    pub code_disable_opt_event: unsafe fn(*mut NoopListener, usize, usize),
    pub code_deopt_event: unsafe fn(*mut NoopListener, usize, u8, usize, i32),
    pub code_dependency_change_event: unsafe fn(*mut NoopListener, usize, usize, *const i8),
    pub weak_code_clear_event: unsafe fn(*mut NoopListener),
    pub is_listening_to_code_events: unsafe fn(*mut NoopListener) -> bool,
    pub allows_code_compaction: unsafe fn(*mut NoopListener) -> bool,
}

pub static NOOP_LISTENER_VTABLE: rt::Const<(rt::VTable<NoopListenerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: NoopListenerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        code_create_event: |p0, p1, p2, p3| unsafe {
            (*p0).code_create_event(CodeTag::from_raw(p1), rt::same_bytes(p2), Ptr::new(p3))
        },
        code_create_event_2: |p0, p1, p2, p3| unsafe {
            (*p0).code_create_event_name(CodeTag::from_raw(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
            (*p0).code_create_event_shared_function_info(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            (*p0).code_create_event_shared_function_info_with_line(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            (*p0).code_create_event_wasm_code(CodeTag::from_raw(p1), Ptr::new(p2), p3, p4, p5, p6)
        },
        callback_event: |p0, p1, p2| unsafe { (*p0).callback_event(rt::same_bytes(p1), p2) },
        getter_callback_event: |p0, p1, p2| unsafe { (*p0).getter_callback_event(rt::same_bytes(p1), p2) },
        setter_callback_event: |p0, p1, p2| unsafe { (*p0).setter_callback_event(rt::same_bytes(p1), p2) },
        regexp_code_create_event: |p0, p1, p2, p3| unsafe {
            (*p0).regexp_code_create_event(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        code_move_event: |p0, p1, p2| unsafe { (*p0).code_move_event(rt::same_bytes(p1), rt::same_bytes(p2)) },
        bytecode_move_event: |p0, p1, p2| unsafe { (*p0).bytecode_move_event(rt::same_bytes(p1), rt::same_bytes(p2)) },
        shared_function_info_move_event: |p0, p1, p2| unsafe { (*p0).shared_function_info_move_event(p1, p2) },
        native_context_move_event: |p0, p1, p2| unsafe { (*p0).native_context_move_event(p1, p2) },
        code_moving_gc_event: |p0| unsafe { (*p0).code_moving_gc_event() },
        code_disable_opt_event: |p0, p1, p2| unsafe {
            (*p0).code_disable_opt_event(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
            (*p0).code_deopt_event(rt::same_bytes(p1), DeoptimizeKind::from_raw(p2), p3, p4)
        },
        code_dependency_change_event: |p0, p1, p2, p3| unsafe {
            (*p0).code_dependency_change_event(rt::same_bytes(p1), rt::same_bytes(p2), Ptr::new(p3))
        },
        weak_code_clear_event: |p0| unsafe { (*p0).weak_code_clear_event() },
        is_listening_to_code_events: |p0| unsafe { (*p0).is_listening_to_code_events() },
        allows_code_compaction: |p0| unsafe { Ptr::new(p0 as *mut LogEventListener).allows_code_compaction() },
    },
},));

pub static NOOP_LISTENER: rt::Global<LeakyObject<NoopListener>> = rt::Global::zeroed();

pub static NOOP_LISTENER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

rt::forward!(NoopListener as New: new() -> Self = Self::new);

pub unsafe fn runtime_new_regexp_with_backtrack_limit(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_new_regexp_with_backtrack_limit_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_new_regexp_with_backtrack_limit_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 3, c"args.length() == 3");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    check_unless_fuzzing!(is_string(args.index(1)), c"IsString(args[1])");
    check_unless_fuzzing!(is_smi_object(args.index(2)), c"IsSmi(args[2])");
    let pattern = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let flags_string = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(1));
    let backtrack_limit = args.smi_value_at(2);
    check_unless_fuzzing!(backtrack_limit >= 0, c"backtrack_limit >= 0");
    let maybe_flags = JSRegExp::flags_from_string(isolate, flags_string);
    check_unless_fuzzing!(maybe_flags.base.base.base.base.base.has_value(), c"maybe_flags.has_value()");
    let flags = *maybe_flags.value_mut();
    let mut result = <DirectHandle<JSRegExp>>::new();
    if !JSRegExp::make(isolate, pattern, flags, backtrack_limit as u32).to(result.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception());
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

pub unsafe fn runtime_is64_bit(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is64_bit_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is64_bit_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(SYSTEM_POINTER_SIZE == 8).base.base)
}

pub unsafe fn runtime_bigint_max_bits(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bigint_max_bits_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_max_bits_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.factory().new_number_young(BigIntBase::MAX_BITS as f64).deref().base
}

pub unsafe fn runtime_is_same_heap_object(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_same_heap_object_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_same_heap_object_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(is_heap_object(args.index(0)), c"IsHeapObject(args[0])");
    check_unless_fuzzing!(is_heap_object(args.index(1)), c"IsHeapObject(args[1])");
    let obj1 = <DirectHandle<HeapObject>>::from_handle(args.at::<HeapObject, Handle_2<HeapObject>>(0));
    let obj2 = <DirectHandle<HeapObject>>::from_handle(args.at::<HeapObject, Handle_2<HeapObject>>(1));
    TaggedObject::from_tagged_impl(
        isolate
            .heap_mut()
            .to_boolean(
                obj1.arrow().arrow_heap_object().arrow().address()
                    == obj2.arrow().arrow_heap_object().arrow().address(),
            )
            .base
            .base,
    )
}

pub unsafe fn runtime_is_shared_string(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_shared_string_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_shared_string_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_heap_object(args.index(0)), c"IsHeapObject(args[0])");
    let obj = <DirectHandle<HeapObject>>::from_handle(args.at::<HeapObject, Handle_2<HeapObject>>(0));
    TaggedObject::from_tagged_impl(
        isolate
            .heap_mut()
            .to_boolean(
                is_string_heap_object(obj.deref_heap_object())
                    && cast::<String, HeapObject, _, DirectHandle<String>>(obj).is_shared(),
            )
            .base
            .base,
    )
}

pub unsafe fn runtime_is_in_writable_shared_space(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_in_writable_shared_space_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_in_writable_shared_space_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    if !is_heap_object(args.index(0)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    let obj = <DirectHandle<HeapObject>>::from_handle(args.at::<HeapObject, Handle_2<HeapObject>>(0));
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(HeapLayout::in_writable_shared_space(obj.deref_heap_object())).base.base,
    )
}

pub unsafe fn runtime_share_object(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_share_object_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_share_object_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    if !V8_FLAGS.shared_heap.to_value() {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"v8_flags.shared_heap".p()));
        }
    }
    // String sharing needs to be enabled explicitly. For simplicity, this runtime
    // function only shares any object if shared strings are enabled.
    if !V8_FLAGS.shared_strings.to_value() {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"v8_flags.shared_strings".p()));
        }
    }
    if is_smi_object(args.index(0)) {
        return args.index(0);
    }
    check_unless_fuzzing!(is_heap_object(args.index(0)), c"IsHeapObject(args[0])");
    let obj = args.at::<HeapObject, Handle_2<HeapObject>>(0);
    let should_throw: ShouldThrow =
        if V8_FLAGS.fuzzing.to_value() { ShouldThrow::DontThrow } else { ShouldThrow::ThrowOnError };
    let maybe_shared = MaybeDirectHandle::from_maybe_handle(Object::share_heap_object(isolate, obj, should_throw));
    let mut shared = DirectHandle::<Object, Handle<Object>>::new();
    check_unless_fuzzing!(maybe_shared.to_handle_direct_handle_ptr(shared.p()), c"maybe_shared.ToHandle(&shared)");
    shared.deref_object()
}

pub unsafe fn runtime_is_in_place_internalizable_string(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_in_place_internalizable_string_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_in_place_internalizable_string_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_heap_object(args.index(0)), c"IsHeapObject(args[0])");
    let obj = <DirectHandle<HeapObject>>::from_handle(args.at::<HeapObject, Handle_2<HeapObject>>(0));
    TaggedObject::from_tagged_impl(
        isolate
            .heap_mut()
            .to_boolean(
                is_string_heap_object(obj.deref_heap_object())
                    && String::is_in_place_internalizable(cast::<String, HeapObject, _, _>(obj.deref_heap_object())),
            )
            .base
            .base,
    )
}

pub unsafe fn runtime_is_internalized_string(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_internalized_string_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_internalized_string_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_heap_object(args.index(0)), c"IsHeapObject(args[0])");
    let obj = <DirectHandle<HeapObject>>::from_handle(args.at::<HeapObject, Handle_2<HeapObject>>(0));
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(is_internalized_string_heap_object(obj.deref_heap_object())).base.base,
    )
}

pub unsafe fn runtime_string_to_c_string(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_to_c_string_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_to_c_string_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    let string = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let mut output_length: usize = 0;
    rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, bytes = string.to_c_string(output_length.p()));
    let result = <DirectHandle<JSArrayBuffer>>::from_handle(
        isolate
            .factory()
            .new_js_array_buffer_and_backing_store(output_length, InitializedFlag::new(false), AllocationType::Young)
            .to_handle_checked(),
    );
    rt::memcpy(result.backing_store(), bytes.get().cast::<rt::c_void>(), output_length);
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub unsafe fn runtime_string_utf8_value(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_utf8_value_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_utf8_value_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    let string = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
    rt::object!(value = Utf8Value::construct(v8_isolate, Local::from_local(Utils::to_local_string(string))));
    let result = <DirectHandle<JSArrayBuffer>>::from_handle(
        isolate
            .factory()
            .new_js_array_buffer_and_backing_store(value.length(), InitializedFlag::new(false), AllocationType::Young)
            .to_handle_checked(),
    );
    rt::memcpy(result.backing_store(), (*value).deref_mut().cast::<rt::c_void>(), value.length());
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub unsafe fn runtime_shared_gc(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_shared_gc_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_shared_gc_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    check_unless_fuzzing!(isolate.has_shared_space(), c"isolate->has_shared_space()");
    isolate.heap_mut().collect_garbage_shared(isolate.main_thread_local_heap(), GarbageCollectionReason::Testing);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_get_weak_collection_size(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_weak_collection_size_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_weak_collection_size_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_weak_collection(args.index(0)), c"IsJSWeakCollection(args[0])");
    let collection =
        <DirectHandle<JSWeakCollection>>::from_handle(args.at::<JSWeakCollection, Handle_2<JSWeakCollection>>(0));
    TaggedObject::from_tagged_impl(
        Smi::from_int(
            cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(collection.table()).number_of_elements()
                as i32,
        )
        .base,
    )
}

pub unsafe fn runtime_set_priority_best_effort(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_priority_best_effort_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_priority_best_effort_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    isolate.set_priority(IsolatePriority::BestEffort);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_set_priority_user_visible(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_priority_user_visible_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_priority_user_visible_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    isolate.set_priority(IsolatePriority::UserVisible);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_set_priority_user_blocking(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_priority_user_blocking_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_priority_user_blocking_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    isolate.set_priority(IsolatePriority::UserBlocking);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_is_efficiency_mode_enabled(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_efficiency_mode_enabled_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_efficiency_mode_enabled_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if isolate.efficiency_mode_enabled() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base)
}

pub unsafe fn runtime_is_undefined_double_enabled(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_undefined_double_enabled_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_undefined_double_enabled_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base)
}

pub unsafe fn runtime_set_battery_saver_mode(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_battery_saver_mode_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_battery_saver_mode_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    if args.at::<Object, Handle<Object>>(0).deref_object().eq(ReadOnlyRoots::from_isolate(isolate)
        .true_value()
        .base
        .base
        .base)
    {
        isolate.set_battery_saver_mode_enabled(true);
    } else {
        isolate.set_battery_saver_mode_enabled(false);
    }
    // If the override flag is set changing the mode has no effect.
    if V8_FLAGS.battery_saver_mode.value().has_value() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base)
}

/// Returns true if the tiering state (liftoff, turbofan) of wasm functions can
/// be asserted in a predictable way.
pub unsafe fn runtime_is_wasm_tiering_predictable(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // Returns true if the tiering state (liftoff, turbofan) of wasm functions can
    // be asserted in a predictable way.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_wasm_tiering_predictable_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_wasm_tiering_predictable_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(args.length(), 0);
    let single_isolate = *G_NUM_ISOLATES_FOR_TESTING.p() == 1;
    let stress_deopt = V8_FLAGS.deopt_every_n_times.to_value() > 0;
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(single_isolate && !stress_deopt).base.base.base,
    )
}

pub unsafe fn runtime_get_feedback(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_feedback_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_feedback_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let function_object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    check_unless_fuzzing!(is_js_function(function_object.deref_object()), c"IsJSFunction(*function_object)");
    let function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(function_object);
    let has_feedback_vector = function.has_feedback_vector();
    let has_bytecode_array = function.shared().has_bytecode_array();
    check_unless_fuzzing!(has_feedback_vector || has_bytecode_array, c"has_feedback_vector || has_bytecode_array");
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_array_buffer_detach_force_wasm(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_array_buffer_detach_force_wasm_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_array_buffer_detach_force_wasm_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // This isn't exposed to fuzzers so doesn't need to handle invalid arguments.
    // DCHECK_LE(args.length(), 2);
    // DCHECK(is_js_array_buffer(*args.at(0)));
    let array_buffer = cast::<JSArrayBuffer, Object, _, Handle_2<JSArrayBuffer>>(args.at::<Object, Handle<Object>>(0));
    // DCHECK(array_buffer->get_backing_store()->is_wasm_memory());
    // DCHECK(!array_buffer->is_shared());
    let force_for_wasm_memory = true;
    maybe_return!(
        JSArrayBuffer::detach(
            DirectHandle::from_handle(array_buffer),
            force_for_wasm_memory,
            DirectHandle::from_handle(args.at_or_undefined(isolate, 1))
        ),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

/// Parses one or two arguments from Smis into ArgType.
/// Returns false if the arguments were not Smis and true otherwise.
pub unsafe fn parse_arguments_for_table_printer_u32(
    args: Ptr<RuntimeArguments>,
    isolate: Ptr<Isolate>,
    arg1: Ptr<u32>,
    arg2: Ptr<u32>,
) -> bool {
    if args.length() > 2 {
        return false;
    }
    if args.length() == 1 {
        let mut smi = TaggedSmi::new();
        if !try_cast::<Smi, Object, _, _, CastTraitsImpl<Smi>, CastTraitsSmi, (), _, CastTraitsSmi, (), _, _, _, _>(
            args.index(0),
            smi.p(),
        ) {
            return false;
        }
        *arg1.m() = Smi::to_int(TaggedObject::from_tagged_impl(smi.base)) as u32;
        *arg2.m() = Smi::to_int(TaggedObject::from_tagged_impl(smi.base)).wrapping_add(1) as u32;
    } else if args.length() == 2 {
        let mut smi = TaggedSmi::new();
        if !try_cast::<Smi, Object, _, _, CastTraitsImpl<Smi>, CastTraitsSmi, (), _, CastTraitsSmi, (), _, _, _, _>(
            args.index(0),
            smi.p(),
        ) {
            return false;
        }
        *arg1.m() = Smi::to_int(TaggedObject::from_tagged_impl(smi.base)) as u32;
        if !try_cast::<Smi, Object, _, _, CastTraitsImpl<Smi>, CastTraitsSmi, (), _, CastTraitsSmi, (), _, _, _, _>(
            args.index(1),
            smi.p(),
        ) {
            return false;
        }
        *arg2.m() = Smi::to_int(TaggedObject::from_tagged_impl(smi.base)) as u32;
    }
    true
}

pub unsafe fn parse_arguments_for_table_printer(
    args: Ptr<RuntimeArguments>,
    isolate: Ptr<Isolate>,
    arg1: Ptr<u16>,
    arg2: Ptr<u16>,
) -> bool {
    if args.length() > 2 {
        return false;
    }
    if args.length() == 1 {
        let mut smi = TaggedSmi::new();
        if !try_cast::<Smi, Object, _, _, CastTraitsImpl<Smi>, CastTraitsSmi, (), _, CastTraitsSmi, (), _, _, _, _>(
            args.index(0),
            smi.p(),
        ) {
            return false;
        }
        *arg1.m() = Smi::to_int(TaggedObject::from_tagged_impl(smi.base)) as u16;
        *arg2.m() = Smi::to_int(TaggedObject::from_tagged_impl(smi.base)).wrapping_add(1) as u16;
    } else if args.length() == 2 {
        let mut smi = TaggedSmi::new();
        if !try_cast::<Smi, Object, _, _, CastTraitsImpl<Smi>, CastTraitsSmi, (), _, CastTraitsSmi, (), _, _, _, _>(
            args.index(0),
            smi.p(),
        ) {
            return false;
        }
        *arg1.m() = Smi::to_int(TaggedObject::from_tagged_impl(smi.base)) as u16;
        if !try_cast::<Smi, Object, _, _, CastTraitsImpl<Smi>, CastTraitsSmi, (), _, CastTraitsSmi, (), _, _, _, _>(
            args.index(1),
            smi.p(),
        ) {
            return false;
        }
        *arg2.m() = Smi::to_int(TaggedObject::from_tagged_impl(smi.base)) as u16;
    }
    true
}

pub unsafe fn print_cpp_heap_pointer_table_impl(
    isolate: Ptr<Isolate>,
    min_handle: u32,
    max_handle: u32,
    entry_filter: impl Fn(CppHeapPointerTag) -> bool + Copy,
) {
    printf(c"CppHeapPointerTable:\n".p(), rt::va!());
    printf(c"Object printing not enabled.\n".p(), rt::va!());
}

pub unsafe fn print_external_pointer_table_impl(
    isolate: Ptr<Isolate>,
    min_handle: u32,
    max_handle: u32,
    entry_filter: impl Fn(ExternalPointerTag) -> bool + Copy,
) {
    printf(c"ExternalPointerTable:\n".p(), rt::va!());
    printf(c"Object printing not enabled.\n".p(), rt::va!());
}

pub unsafe fn runtime_debug_print_cpp_heap_pointer_table(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_print_cpp_heap_pointer_table_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_print_cpp_heap_pointer_table_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let mut min_handle: u32 = u32::MIN;
    let mut max_handle: u32 = u32::MAX;
    if !parse_arguments_for_table_printer_u32(args.p(), isolate, min_handle.p(), max_handle.p()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    print_cpp_heap_pointer_table_impl(isolate, min_handle, max_handle, |_: CppHeapPointerTag| -> bool { true });
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_debug_print_cpp_heap_pointer_table_filter_tag(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_print_cpp_heap_pointer_table_filter_tag_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_print_cpp_heap_pointer_table_filter_tag_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let min_handle: u32 = u32::MIN;
    let max_handle: u32 = u32::MAX;
    let mut min_tag = cpp_heap_pointer_tag::FIRST_TAG;
    let mut max_tag = cpp_heap_pointer_tag::LAST_TAG;
    if !parse_arguments_for_table_printer(args.p(), isolate, min_tag.p(), max_tag.p()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    print_cpp_heap_pointer_table_impl(isolate, min_handle, max_handle, move |tag: CppHeapPointerTag| {
        tag >= min_tag && tag < max_tag
    });
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_debug_print_external_pointer_table(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_print_external_pointer_table_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_print_external_pointer_table_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let mut min_handle: u32 = u32::MIN;
    let mut max_handle: u32 = u32::MAX;
    if !parse_arguments_for_table_printer_u32(args.p(), isolate, min_handle.p(), max_handle.p()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    print_external_pointer_table_impl(isolate, min_handle, max_handle, |_: ExternalPointerTag| -> bool { true });
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_debug_print_external_pointer_table_filter_tag(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_print_external_pointer_table_filter_tag_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_print_external_pointer_table_filter_tag_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let min_handle: u32 = u32::MIN;
    let max_handle: u32 = u32::MAX;
    let mut min_tag = FIRST_EXTERNAL_POINTER_TAG;
    let mut max_tag = LAST_EXTERNAL_POINTER_TAG;
    if !parse_arguments_for_table_printer(args.p(), isolate, min_tag.p(), max_tag.p()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    print_external_pointer_table_impl(isolate, min_handle, max_handle, move |tag: ExternalPointerTag| {
        tag >= min_tag && tag < max_tag
    });
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_get_hole_nan_upper(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_hole_nan_upper_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_hole_nan_upper_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 0, c"args.length() == 0");
    isolate.factory().new_number_from_uint_young(HOLE_NAN_UPPER32).deref().base
}

pub unsafe fn runtime_get_hole_nan_lower(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_hole_nan_lower_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_hole_nan_lower_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 0, c"args.length() == 0");
    isolate.factory().new_number_from_uint_young(HOLE_NAN_LOWER32).deref().base
}

pub unsafe fn runtime_get_hole_nan(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_hole_nan_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_hole_nan_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 0, c"args.length() == 0");
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .new_heap_number_from_bits::<{ AllocationType::Young as u8 }, Isolate>(HOLE_NAN_INT64)
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_get_undefined_nan(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_undefined_nan_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_undefined_nan_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 0, c"args.length() == 0");
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .new_heap_number_from_bits::<{ AllocationType::Young as u8 }, Isolate>(UNDEFINED_NAN_INT64)
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_get_bytecode(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_bytecode_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_bytecode_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_function(args.index(0)), c"IsJSFunction(args[0])");
    let function = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    let shared = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), isolate);
    if !shared.has_bytecode_array() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let bytecode_array =
        <DirectHandle<BytecodeArray>>::with_object(shared.get_bytecode_array_isolate(isolate), isolate);
    if V8_FLAGS.print_bytecode.to_value() {
        printf(c"%%GetBytecode:\n".p(), rt::va!());
        rt::object!(os = StdoutStream::construct());
        bytecode_array.disassemble(os.cast());
        os.cast::<ostream>().shl(Some(flush_plain));
    }
    let length = bytecode_array.length();
    let bytecode_buffer = isolate
        .factory()
        .new_js_array_buffer_and_backing_store(length as usize, InitializedFlag::new(false), AllocationType::Young)
        .to_handle_checked();
    rt::memcpy(
        bytecode_buffer.backing_store(),
        Ptr::new(bytecode_array.get_first_bytecode_address() as *mut rt::c_void),
        length as usize,
    );
    let constant_pool = <DirectHandle<TrustedFixedArray>>::with_object(bytecode_array.constant_pool(), isolate);
    let cp_length = *Ptr::to(&mut constant_pool.ulength()).value_move();
    let constant_pool_array = isolate.factory().new_js_array(
        cp_length as i32,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    );
    for i in 0..cp_length {
        let value = Handle::<Object>::with_object_object(constant_pool.get(i), isolate);
        if Object::set_element(
            isolate,
            DirectHandle::from_handle_js_array(constant_pool_array),
            i,
            DirectHandle::from_handle(value),
            ShouldThrow::ThrowOnError,
        )
        .is_empty()
        {
            rt::dcheck!(isolate.has_exception());
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    let handler_table = <DirectHandle<TrustedByteArray>>::with_object(bytecode_array.handler_table(), isolate);
    let ht_length = *Ptr::to(&mut handler_table.ulength()).value_move() as usize;
    let handler_table_buffer = isolate
        .factory()
        .new_js_array_buffer_and_backing_store(ht_length, InitializedFlag::new(false), AllocationType::Young)
        .to_handle_checked();
    rt::memcpy(handler_table_buffer.backing_store(), handler_table.begin().cast::<rt::c_void>(), ht_length);
    let result = isolate.factory().new_js_object(
        DirectHandle::from_handle(isolate.object_function()),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    JSObject::add_property_str(
        isolate,
        DirectHandle::from_handle(result),
        c"bytecode".p(),
        DirectHandle::from_handle_js_array_buffer(bytecode_buffer),
        NONE,
    );
    JSObject::add_property_str(
        isolate,
        DirectHandle::from_handle(result),
        c"constant_pool".p(),
        DirectHandle::from_handle_js_array(constant_pool_array),
        NONE,
    );
    JSObject::add_property_str(
        isolate,
        DirectHandle::from_handle(result),
        c"handler_table".p(),
        DirectHandle::from_handle_js_array_buffer(handler_table_buffer),
        NONE,
    );
    JSObject::add_property_str(
        isolate,
        DirectHandle::from_handle(result),
        c"frame_size".p(),
        DirectHandle::from_handle_number(isolate.factory().new_number_from_int(bytecode_array.frame_size())),
        NONE,
    );
    JSObject::add_property_str(
        isolate,
        DirectHandle::from_handle(result),
        c"parameter_count".p(),
        DirectHandle::from_handle_number(
            isolate.factory().new_number_from_int(bytecode_array.parameter_count() as i32),
        ),
        NONE,
    );
    JSObject::add_property_str(
        isolate,
        DirectHandle::from_handle(result),
        c"max_arguments".p(),
        DirectHandle::from_handle_number(isolate.factory().new_number_from_int(bytecode_array.max_arguments() as i32)),
        NONE,
    );
    JSObject::add_property_str(
        isolate,
        DirectHandle::from_handle(result),
        c"incoming_new_target_or_generator_register".p(),
        DirectHandle::from_handle_number(
            isolate.factory().new_number_from_int(bytecode_array.incoming_new_target_or_generator_register().index()),
        ),
        NONE,
    );
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub unsafe fn runtime_install_bytecode(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_install_bytecode_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_install_bytecode_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(is_js_function(args.index(0)), c"IsJSFunction(args[0])");
    check_unless_fuzzing!(is_js_object(args.index(1)), c"IsJSObject(args[1])");
    let function = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    let input = args.at::<JSObject, Handle_2<JSObject>>(1);
    let get_int_property = move |name: Ptr<i8>| -> Maybe<i32> {
        let mut val = Handle::<Object>::new();
        if !JSReceiver::get_property_str(isolate, DirectHandle::from_handle_js_object(input), name).to_2(val.p()) {
            rt::dcheck!(isolate.has_exception());
            return nothing::<i32>();
        }
        let mut result_obj = Handle::<Object>::new();
        if !Object::to_int32_handle(isolate, val).to_3::<_, Handle<Number>>(result_obj.p()) {
            rt::dcheck!(isolate.has_exception());
            return nothing::<i32>();
        }
        let mut result: i32 = 0;
        check!(
            Object::to_int32_object(result_obj.deref_object(), result.p()),
            c"Object::ToInt32(*result_obj, &result)"
        );
        just_copy(result)
    };
    let mut bytecode_obj = Handle::<Object>::new();
    let isolate_2 = isolate;
    if !JSReceiver::get_property_str(isolate, DirectHandle::from_handle_js_object(input), c"bytecode".p())
        .to_2(bytecode_obj.p())
    {
        rt::dcheck!(isolate_2.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate_2).exception().base.base.base);
    }
    check_unless_fuzzing!(is_js_array_buffer(bytecode_obj.deref_object()), c"IsJSArrayBuffer(*bytecode_obj)");
    let bytecode_buffer = cast::<JSArrayBuffer, Object, _, Handle_2<JSArrayBuffer>>(bytecode_obj);
    let mut cp_obj = Handle::<Object>::new();
    let isolate_3 = isolate;
    if !JSReceiver::get_property_str(isolate, DirectHandle::from_handle_js_object(input), c"constant_pool".p())
        .to_2(cp_obj.p())
    {
        rt::dcheck!(isolate_3.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate_3).exception().base.base.base);
    }
    check_unless_fuzzing!(is_js_array(cp_obj.deref_object()), c"IsJSArray(*cp_obj)");
    let cp_array = cast::<JSArray, Object, _, Handle_2<JSArray>>(cp_obj);
    let cp_length = Smi::to_uint(cp_array.length().base);
    let constant_pool = <DirectHandle<TrustedFixedArray>>::from_handle(
        isolate.factory().new_trusted_fixed_array(cp_length, AllocationType::Trusted),
    );
    for i in 0..cp_length {
        let mut val = Handle::<Object>::new();
        let isolate_4 = isolate;
        if !JSReceiver::get_element(isolate, DirectHandle::from_handle_js_array(cp_array), i).to_2(val.p()) {
            rt::dcheck!(isolate_4.has_exception());
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate_4).exception().base.base.base);
        }
        constant_pool.set_value(i, val.deref_object(), DEFAULT_MODE);
    }
    let mut ht_obj = Handle::<Object>::new();
    let isolate_4 = isolate;
    if !JSReceiver::get_property_str(isolate, DirectHandle::from_handle_js_object(input), c"handler_table".p())
        .to_2(ht_obj.p())
    {
        // DCHECK((isolate)->has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate_4).exception().base.base.base);
    }
    check_unless_fuzzing!(is_js_array_buffer(ht_obj.deref_object()), c"IsJSArrayBuffer(*ht_obj)");
    let ht_buffer = cast::<JSArrayBuffer, Object, _, Handle_2<JSArrayBuffer>>(ht_obj);
    let ht_length = ht_buffer.byte_length() as u32;
    let ht_data = ht_buffer.backing_store().cast::<u8>();
    let handler_table = <DirectHandle<TrustedByteArray>>::from_handle(
        isolate.factory().new_trusted_byte_array(ht_length, AllocationType::Trusted),
    );
    rt::memcpy(handler_table.begin().cast::<rt::c_void>(), ht_data.cast::<rt::c_void>(), ht_length as usize);
    let mut frame_size: i32 = 0;
    let isolate_5 = isolate;
    if !get_int_property(c"frame_size".p()).to(frame_size.p()) {
        // DCHECK((isolate)->has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate_5).exception().base.base.base);
    }
    let mut parameter_count: i32 = 0;
    let isolate_6 = isolate;
    if !get_int_property(c"parameter_count".p()).to(parameter_count.p()) {
        // DCHECK((isolate)->has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate_6).exception().base.base.base);
    }
    let mut max_arguments: i32 = 0;
    let isolate_7 = isolate;
    if !get_int_property(c"max_arguments".p()).to(max_arguments.p()) {
        // DCHECK((isolate)->has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate_7).exception().base.base.base);
    }
    let mut incoming_reg_index: i32 = 0;
    let isolate_8 = isolate;
    if !get_int_property(c"incoming_new_target_or_generator_register".p()).to(incoming_reg_index.p()) {
        // DCHECK((isolate)->has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate_8).exception().base.base.base);
    }
    let length = bytecode_buffer.byte_length() as i32;
    let raw_bytecodes = bytecode_buffer.backing_store().cast::<u8>();
    let new_bytecode = isolate.factory().new_bytecode_array::<Isolate>(
        length,
        raw_bytecodes,
        frame_size,
        parameter_count as u16,
        max_arguments as u16,
        constant_pool,
        handler_table,
    );
    new_bytecode.set_incoming_new_target_or_generator_register(Register::new(incoming_reg_index));
    rt::object!(zone = Zone::construct(isolate.allocator(), c"Runtime_InstallBytecode".p()));
    BytecodeVerifier::verify(IsolateForSandbox::from_isolate(isolate), new_bytecode, zone);
    if V8_FLAGS.print_bytecode.to_value() {
        printf(c"%%InstallBytecode:\n".p(), rt::va!());
        rt::object!(os = StdoutStream::construct());
        new_bytecode.disassemble(os.cast());
        os.cast::<ostream>().shl(Some(flush_plain));
    }
    let shared = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), isolate);
    if shared.is_compiled() {
        SharedFunctionInfo::discard_compiled(isolate, shared);
    }
    shared.set_bytecode_array(new_bytecode.deref());
    if function.has_attached_optimized_code(IsolateForSandbox::from_isolate(isolate)) {
        Deoptimizer::deoptimize_function(
            function.deref(),
            LazyDeoptimizeReason::Testing,
            function.code(IsolateForSandbox::from_isolate(isolate)),
        );
    }
    function.update_code(
        isolate,
        isolate.builtins().code_handle(builtin::InterpreterEntryTrampoline).deref(),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

/// The header, trusted section and source of a code cache made by
/// %GetCodeCache.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheForTesting {
    pub source: vector<u16, allocator<u16>>,
    pub header_and_trusted_section: vector<u8, allocator<u8>>,
}

impl CodeCacheForTesting {
    #[inline]
    pub unsafe fn new() -> Self { Self { source: vector::new(), header_and_trusted_section: vector::new() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.header_and_trusted_section.destroy();
        self.source.destroy();
    }
}

rt::forward!(CodeCacheForTesting as New: new() -> Self = Self::new);

impl CodeCacheForTesting {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::CodeCacheForTesting;
}

/// Compiles and serializes a script. Returns {cache, untrusted}: a handle to the
/// header and trusted section, and a copy of the untrusted section, for
/// %consume_code_cache.
pub unsafe fn runtime_get_code_cache(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // Compiles and serializes a script. Returns {cache, untrusted}: a handle to the
    // header and trusted section, and a copy of the untrusted section, for
    // %consume_code_cache.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_code_cache_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_code_cache_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !FlagValues::CODE_CACHE_FUZZING.to_value() {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"v8_flags.code_cache_fuzzing".p()));
        }
    }
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    let source =
        String::flatten_isolate_string_handle(isolate, args.at::<String, Handle_2<String>>(0), AllocationType::Young);
    let script_details = ScriptDetails::new();
    let mut compilation_details = CompilationDetails::new();
    let mut shared = <DirectHandle<SharedFunctionInfo>>::new();
    if !Compiler::get_shared_function_info_for_script(
        isolate,
        source,
        script_details.p(),
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheNoReason,
        NativesFlag::NOT_NATIVES_CODE,
        compilation_details.p(),
    )
    .to_handle(shared.p())
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::with_ptr(CodeSerializer::serialize(isolate, handle(shared.deref(), isolate))));
    if !cached_data.to_bool() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let cache = Vector::with_data(cached_data.data, cached_data.length as usize);
    let untrusted_payload = CodeSerializer::untrusted_payload_for_testing(cache);
    rt::scoped!(shared_ptr<CodeCacheForTesting>, entry = make_shared::<CodeCacheForTesting>());
    let source_length = source.length();
    entry.source.resize(source_length as usize);
    String::write_to_flat(source.deref(), entry.source.data_mut(), 0, source_length);
    entry.header_and_trusted_section.assign_first::<_, u8>(cache.begin(), untrusted_payload.begin());
    let estimated_size =
        entry.header_and_trusted_section.size().wrapping_add(entry.source.size().wrapping_mul(size_of::<u16>()));
    let managed =
        <DirectHandle<CppGCManaged<CodeCacheForTesting>>>::from_handle(CppGCManaged::<CodeCacheForTesting>::create(
            isolate,
            estimated_size,
            shared_ptr::new_move(entry.p()),
            AllocationType::Young,
        ));
    let untrusted = isolate
        .factory()
        .new_js_array_buffer_and_backing_store(
            untrusted_payload.size(),
            InitializedFlag::new(false),
            AllocationType::Young,
        )
        .to_handle_checked();
    rt::memcpy(untrusted.backing_store(), untrusted_payload.begin().cast::<rt::c_void>(), untrusted_payload.size());
    let result = isolate.factory().new_js_object(
        DirectHandle::from_handle(isolate.object_function()),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    JSObject::add_property_str(
        isolate,
        DirectHandle::from_handle(result),
        c"cache".p(),
        DirectHandle::<Object, Handle<Object>>::from_direct_handle_code_cache_for_testing(managed),
        NONE,
    );
    JSObject::add_property_str(
        isolate,
        DirectHandle::from_handle(result),
        c"untrusted".p(),
        DirectHandle::from_handle_js_array_buffer(untrusted),
        NONE,
    );
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

/// Consumes the header and trusted section of a %GetCodeCache result with the
/// given untrusted section, and runs the script. Returns its completion value,
/// or undefined if the cache was rejected.
pub unsafe fn runtime_consume_code_cache(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // Consumes the header and trusted section of a %GetCodeCache result with the
    // given untrusted section, and runs the script. Returns its completion value,
    // or undefined if the cache was rejected.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_consume_code_cache_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_consume_code_cache_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !FlagValues::CODE_CACHE_FUZZING.to_value() {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".p(), rt::va!(c"v8_flags.code_cache_fuzzing".p()));
        }
    }
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(is_cpp_gc_managed_base(args.index(0)), c"IsCppGCManagedBase(args[0])");
    check_unless_fuzzing!(is_js_array_buffer(args.index(1)), c"IsJSArrayBuffer(args[1])");
    // Checks that the handle refers to a CodeCacheForTesting.
    rt::scoped!(
        CppGCManagedPtr<CodeCacheForTesting>,
        entry = cast::<CppGCManaged<CodeCacheForTesting>, Object, _, Tagged<CppGCManaged<CodeCacheForTesting>>>(
            args.index(0)
        )
        .ptr::<{ TypeIdForManaged::<CodeCacheForTesting>::VALUE as u32 }>()
    );
    let buffer = <DirectHandle<JSArrayBuffer>>::from_handle(args.at::<JSArrayBuffer, Handle_2<JSArrayBuffer>>(1));
    let source = <DirectHandle<String>>::from_handle(
        isolate
            .factory()
            .new_string_from_two_byte(vector_of(entry.arrow_mut().source.p()).to_vector(), AllocationType::Young)
            .to_handle_checked(),
    );
    // Copy the untrusted section out of the sandbox first.
    rt::object!(vector<u8, allocator<u8>>, cache = CodeSerializer::with_untrusted_payload_for_testing(vector_of(entry.arrow_mut().header_and_trusted_section.p()).to_vector(), Vector::<u8>::with_data(buffer.backing_store().cast(), buffer.get_byte_length())));
    let maybe_shared: MaybeDirectHandle<SharedFunctionInfo> = {
        rt::object!(guarded_cache = GuardedCodeCacheForTesting::construct(cache.data_mut(), cache.size() as i32));
        rt::object!(cached_data = AlignedCachedData::construct(guarded_cache.data(), guarded_cache.length()));
        let script_details = ScriptDetails::new();
        CodeSerializer::deserialize(isolate, cached_data, source, script_details.p(), MaybeDirectHandle::new())
    };
    let mut shared = <DirectHandle<SharedFunctionInfo>>::new();
    if !maybe_shared.to_handle(shared.p()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // Run it like a script: calling the top-level function directly would skip
    // setting up the script context.
    let function: DirectHandle<JSFunction> = {
        rt::local!(
            t = JSFunctionBuilder::construct(
                isolate,
                shared,
                <DirectHandle<contexts::Context>>::from_handle_native_context(isolate.native_context())
            )
        );
        <DirectHandle<JSFunction>>::from_handle(t.build())
    };
    return_result_or_failure_5!(
        isolate,
        Execution::call_script(
            isolate,
            function,
            DirectHandle::<Object, Handle<Object>>::from_handle_js_global_proxy(isolate.global_proxy()),
            DirectHandle::from_handle_fixed_array(isolate.factory().empty_fixed_array())
        )
    );
}

pub unsafe fn runtime_allocate_heap_number_with_value(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_allocate_heap_number_with_value_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_allocate_heap_number_with_value_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let result = Object::to_number_object_handle(isolate, handle(args.index(0), isolate));
    let mut result_handle = DirectHandle::<Number, Handle<Number>>::new();
    if !result.to_handle_direct_handle_direct_handle_ptr(result_handle.p()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // Force HeapNumber, even if the value is representable as a Smi.
    if is_smi_object(result_handle.deref().base) {
        return TaggedObject::from_tagged_impl(
            isolate.factory().new_heap_number_young(Smi::to_int(result_handle.deref().base) as f64).deref().base.base,
        );
    }
    result_handle.deref().base
}

/// Blocks the background compiler (or other background tasks) at the specified
/// synchronization point. The task will remain blocked until %Resume is called.
/// This is primarily used for deterministically testing race conditions.
pub unsafe fn runtime_block_at(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // Blocks the background compiler (or other background tasks) at the specified
    // synchronization point. The task will remain blocked until %Resume is called.
    // This is primarily used for deterministically testing race conditions.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_block_at_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_block_at_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(
        V8_FLAGS.allow_natives_syntax.to_value() || V8_FLAGS.allow_natives_for_differential_fuzzing.to_value(),
        c"v8_flags.allow_natives_syntax || v8_flags.allow_natives_for_differential_fuzzing"
    );
    // DCHECK_EQ(2, args.length());
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    check_unless_fuzzing!(is_smi_object(args.index(1)), c"IsSmi(args[1])");
    let phase_name = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let timeout = TimeDelta::from_milliseconds(args.smi_value_at(1) as isize);
    {
        rt::temp!(t, string);
        SynchronizationPointSupport::get().request_block_at(
            {
                phase_name.to_std_string(t.p());
                t.live()
            },
            timeout,
        );
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

/// Resumes a background compiler (or other background task) that was previously
/// blocked by %block_at at the specified synchronization point.
pub unsafe fn runtime_resume(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // Resumes a background compiler (or other background task) that was previously
    // blocked by %block_at at the specified synchronization point.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_resume_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_resume_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(
        V8_FLAGS.allow_natives_syntax.to_value() || V8_FLAGS.allow_natives_for_differential_fuzzing.to_value(),
        c"v8_flags.allow_natives_syntax || v8_flags.allow_natives_for_differential_fuzzing"
    );
    // DCHECK_EQ(1, args.length());
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    let phase_name = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let success: bool = {
        rt::temp!(t, string);
        SynchronizationPointSupport::get().resume(
            ({
                phase_name.to_std_string(t.p());
                t.live()
            })
            .to_basic_string_view(),
        )
    };
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(success).base.base)
}

/// Waits until the given synchronization point is reached. Throws an exception
/// if the point is not armed or if a timeout is reached. The timeout is
/// provided in milliseconds.
pub unsafe fn runtime_wait_until_blocked(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // Waits until the given synchronization point is reached. Throws an exception
    // if the point is not armed or if a timeout is reached. The timeout is
    // provided in milliseconds.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wait_until_blocked_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wait_until_blocked_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(
        V8_FLAGS.allow_natives_syntax.to_value() || V8_FLAGS.allow_natives_for_differential_fuzzing.to_value(),
        c"v8_flags.allow_natives_syntax || v8_flags.allow_natives_for_differential_fuzzing"
    );
    // DCHECK_EQ(2, args.length());
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    check_unless_fuzzing!(is_smi_object(args.index(1)), c"IsSmi(args[1])");
    let phase_name = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let mut timeout = TimeDelta::from_milliseconds(args.smi_value_at(1) as isize);
    rt::object!(string, phase_name_str = phase_name.to_std_string());
    let mut success = false;
    isolate.main_thread_local_heap().execute_while_parked(RuntimeWaitUntilBlockedImplClosure {
        success: success.p(),
        phase_name_str,
        timeout: timeout.p(),
    });
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(success).base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeWaitUntilBlockedImplClosure {
    pub success: Ptr<bool>,
    pub phase_name_str: Ptr<string>,
    pub timeout: Ptr<TimeDelta>,
}

impl RuntimeWaitUntilBlockedImplClosure {
    #[inline]
    pub unsafe fn call(&self) {
        *self.success.m() = SynchronizationPointSupport::get()
            .wait_until_blocked(self.phase_name_str.to_basic_string_view(), *self.timeout);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/runtime/runtime_test.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
