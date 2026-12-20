// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-test.cc

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::imports::{fflush, fileno, stderr, stdout};
use crate::include::{v8_isolate, v8_object};
use crate::include::v8_callbacks::{ModifyCodeGenerationFromStringsResult, NO_GC_CALLBACK_FLAGS};
use crate::include::v8_context::Context;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_internal::{
    ExternalPointerTag, FIRST_EXTERNAL_POINTER_TAG, LAST_EXTERNAL_POINTER_TAG, ManagedTypeId,
};
use crate::include::v8_isolate::{GarbageCollectionType, IsolatePriority};
use crate::include::v8_local_handle::{Local, LocalVector, MaybeLocal};
use crate::include::v8_maybe::{Dtor, Maybe, New, just_copy};
use crate::include::v8_object::SideEffectType;
use crate::include::v8_primitive::Utf8Value;
use crate::include::v8_sandbox::{CppHeapPointerTag, cpp_heap_pointer_tag};
use crate::include::v8_script::{CachedData, CompilationDetails, NoCacheReason, ScriptCompiler};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::iomanip::{print___iom_t5, setprecision_2};
use crate::lib::ios::{dec, hex, ios_base};
use crate::lib::iterator::{__wrap_iter, ne_wrap_iter, reverse_iterator};
use crate::lib::math::{isnan, isnan_f64};
use crate::lib::memory::{UniquePtrArray_2, allocator, default_delete, make_shared, shared_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalFnFunction_4, optional};
use crate::lib::ostream::{flush, ostream, print_str};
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
    AllowAllocation, InitializedFlag, PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck, SafeHeapObjectSize,
};
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::vector::{ConstVector, vector_of};
use crate::src::builtins::builtins::Builtins;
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
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::logging::cmp_ne_impl_string;
use crate::src::copies::include::v8_maybe::nothing_i32;
use crate::src::copies::lib::optional::{eq_value_code_kind, ne_value_code_kind};
use crate::src::copies::lib::ostream::endl;
use crate::src::debug::debug_evaluate::DebugEvaluate;
use crate::src::debug::debug_interface::EvaluateGlobalMode;
use crate::src::deoptimizer::deoptimize_reason::LazyDeoptimizeReason;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::diagnostics::code_tracer::CodeTracerScope;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{
    JavaScriptFrame, JavaScriptStackFrameIterator, MaglevFrame, StackFrame, UnoptimizedJSFrame,
};
use crate::src::execution::isolate::{
    Isolate, PrintStackMode, assign_return_failure_on_exception, assign_return_on_exception_value, maybe_return,
    return_result_or_failure, return_result_or_failure_2,
};
use crate::src::execution::local_isolate::Call;
use crate::src::execution::protectors::Protectors;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::tiering_manager::{TieringManager, trace_manual_recompile};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::allocation_observer::PauseAllocationObserversScope;
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{AlwaysAllocateScopeForTesting, Heap};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::large_spaces::LargeObjectSpace;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::new_spaces::{PagedNewSpace, PagedSpaceForNewSpace, SemiSpaceNewSpace};
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::ic::stub_cache::StubCache;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::logging::code_events::{CodeTag, LogEventListener, Logger};
use crate::src::maglev::maglev::Maglev;
use crate::src::maglev::maglev_concurrent_dispatcher::MaglevConcurrentDispatcher;
use crate::src::numbers::conversions::number_to_uint32;
use crate::src::objects::{contexts, objects};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bigint::BigIntBase;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, trusted_cast, try_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase, TrustedFixedArray};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase, TrustedByteArray};
use crate::src::objects::hash_table::{EphemeronHashTable, HashTableBase};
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
use crate::src::objects::js_regexp::{IrRegExpData, JSRegExp, RegExpData, RegExpDataType};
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
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::zone::zone::Zone;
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
                crate::src::base::logging::v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!($text.as_ptr()));
            }
        }
    };
}
pub(crate) use check_unless_fuzzing;

pub unsafe fn check_marked_for_manual_optimization(isolate: *mut Isolate, function: Tagged<JSFunction>) -> bool {
    if !ManualOptimizationTable::is_marked_for_manual_optimization(isolate, function) {
        printf(c"Error: Function ".as_ptr(), rt::va!());
        short_print(function.base.base, *stdout.p());
        printf(c" should be prepared for optimization with %%PrepareFunctionForOptimization before  %%OptimizeFunctionOnNextCall / %%OptimizeMaglevOnNextCall".as_ptr(), rt::va!());
        return false;
    }
    true
}

pub unsafe fn runtime_clear_megamorphic_stub_cache(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_clear_megamorphic_stub_cache_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_clear_megamorphic_stub_cache_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    StubCache::clear(Isolate::load_stub_cache(isolate));
    StubCache::clear(Isolate::store_stub_cache(isolate));
    StubCache::clear(Isolate::define_own_stub_cache(isolate));
    StubCache::clear(Isolate::has_stub_cache(isolate));
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_construct_double(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_construct_double_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_construct_double_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // This isn't exposed to fuzzers so doesn't need to handle invalid arguments.
    // DCHECK_EQ(args.length(), 2);
    let hi = number_to_uint32(args.index(0));
    let lo = number_to_uint32(args.index(1));
    let result = ((hi as usize) << 32) | lo as usize;
    FactoryBase::<Factory>::new_number_young(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        uint64_to_double(result),
    )
    .deref_2()
    .base
}

pub unsafe fn runtime_string_is_flat(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_is_flat_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_is_flat_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(args.length(), 1);
    let s = DirectHandle::from_handle(args.at::<String>(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), String::is_flat(s.arrow().arrow().arrow())).base.base,
    )
}

pub unsafe fn runtime_string_is_one_byte_representation(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_is_one_byte_representation_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_is_one_byte_representation_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    let s = DirectHandle::from_handle(args.at::<String>(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), String::is_one_byte_representation(s.arrow().arrow().arrow()))
            .base
            .base,
    )
}

pub unsafe fn runtime_construct_cons_string(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_construct_cons_string_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_construct_cons_string_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    check_unless_fuzzing!(is_string(args.index(1)), c"IsString(args[1])");
    let left = DirectHandle::from_handle(args.at::<String>(0));
    let right = DirectHandle::from_handle(args.at::<String>(1));
    check_unless_fuzzing!(
        String::length(left.arrow().arrow().arrow()).wrapping_add(String::length(right.arrow().arrow().arrow()))
            >= ConsString::MIN_LENGTH,
        c"left->length() + right->length() >= ConsString::kMinLength"
    );
    check_unless_fuzzing!(
        String::length(left.arrow().arrow().arrow()).wrapping_add(String::length(right.arrow().arrow().arrow()))
            <= String::MAX_LENGTH,
        c"left->length() + right->length() <= String::kMaxLength"
    );
    TaggedObject::from_tagged_impl(
        FactoryBase::<Factory>::new_cons_string_left_direct_handle(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            left,
            right,
            AllocationType::Young,
        )
        .to_handle_checked()
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_construct_sliced_string(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_construct_sliced_string_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_construct_sliced_string_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    check_unless_fuzzing!(is_smi_object(args.index(1)), c"IsSmi(args[1])");
    let string = args.at::<String>(0);
    let index = args.smi_value_at(1) as u32;
    check_unless_fuzzing!(index < String::length(string.arrow().arrow()), c"index < string->length()");
    let sliced_string = DirectHandle::from_handle(Factory::new_sub_string_handle(
        Isolate::factory(isolate),
        string,
        index,
        String::length(string.arrow().arrow()),
    ));
    check_unless_fuzzing!(is_sliced_string_heap_object(sliced_string.deref().base), c"IsSlicedString(*sliced_string)");
    TaggedObject::from_tagged_impl(sliced_string.deref().base.base)
}

pub unsafe fn runtime_construct_internalized_string(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_construct_internalized_string_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_construct_internalized_string_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    let string = args.at::<String>(0);
    let internalized = DirectHandle::from_handle(Factory::internalize_string_string(Isolate::factory(isolate), string));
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
    check!(is_internalized_string_heap_object(string.deref().base) || (is_thin_string_heap_object(string.deref().base) && is_internalized_string_heap_object(ThinString::actual(cast::<ThinString, String, _, Tagged<ThinString>>(string.deref()).arrow()).base)) || HeapLayout::in_any_shared_space(string.deref().base) || Isolate::is_executing_api_interrupt(isolate), c"IsInternalizedString(*string) || (IsThinString(*string) && IsInternalizedString(Cast<ThinString>(*string)->actual())) || HeapLayout::InAnySharedSpace(*string) || isolate->is_executing_api_interrupt()");
    check!(is_internalized_string_heap_object(internalized.deref().base), c"IsInternalizedString(*internalized)");
    TaggedObject::from_tagged_impl(internalized.deref().base.base)
}

pub unsafe fn runtime_construct_thin_string(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_construct_thin_string_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_construct_thin_string_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    let mut string = args.at::<String>(0);
    if is_thin_string_heap_object(string.deref().base) {
        return TaggedObject::from_tagged_impl(string.deref().base.base);
    }
    check_unless_fuzzing!(!Isolate::is_executing_api_interrupt(isolate), c"!isolate->is_executing_api_interrupt()");
    if !is_cons_string(string.deref().base) {
        check_unless_fuzzing!(
            String::length(string.arrow().arrow()) >= ConsString::MIN_LENGTH,
            c"string->length() >= ConsString::kMinLength"
        );
        // Allocate in old space to ensure it stays thin.
        string = FactoryBase::<Factory>::new_cons_string_string_2::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            DirectHandle::from_handle(string),
            String::length(string.arrow().arrow()) as i32,
            String::is_one_byte_representation(string.arrow().arrow()),
            AllocationType::Old,
        );
    }
    check!(is_cons_string(string.deref().base), c"IsConsString(*string)");
    let internalized = DirectHandle::from_handle(Factory::internalize_string_string(Isolate::factory(isolate), string));
    let _cmp = cmp_ne_impl_string(internalized.deref(), string.deref());
    rt::check!(_cmp, v8_fatal, c"*internalized != *string");
    check!(is_thin_string_heap_object(string.deref().base), c"IsThinString(*string)");
    TaggedObject::from_tagged_impl(string.deref().base.base)
}

pub unsafe fn runtime_deoptimize_function(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_deoptimize_function_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_deoptimize_function_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let function_object = args.at::<Object>(0);
    check_unless_fuzzing!(is_js_function(function_object.deref_object()), c"IsJSFunction(*function_object)");
    let function = cast::<JSFunction, Object, _, Handle<JSFunction>>(function_object);
    if JSFunction::is_tiering_requested_or_in_progress(function.arrow().arrow(), isolate) {
        if JSFunction::tiering_in_progress(function.arrow().arrow()) {
            // Abort optimization so that calling deoptimize_function on a function
            // currently being optimized ends up with a non-optimized function.
            Isolate::abort_concurrent_optimization(isolate, BlockingBehavior::Block);
        }
        JSFunction::reset_tiering_requests(function.arrow().arrow(), isolate);
    }
    if JSFunction::has_attached_optimized_code(function.arrow().arrow(), IsolateForSandbox::new(isolate)) {
        Deoptimizer::deoptimize_function(
            function.deref(),
            LazyDeoptimizeReason::Testing,
            JSFunction::code(function.arrow().arrow(), IsolateForSandbox::new(isolate)),
        );
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_deoptimize_now(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_deoptimize_now_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_deoptimize_now_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut function = DirectHandle::<JSFunction>::new();
    // Find the JavaScript function on the top of the stack.
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    if !JavaScriptStackFrameIterator::done(it) {
        function = direct_handle_tagged::<JSFunction, Tagged<JSFunction>>(
            JavaScriptFrame::function(JavaScriptStackFrameIterator::frame(it)),
            isolate,
        );
    }
    check_unless_fuzzing!(!function.is_null(), c"!function.is_null()");
    if JavaScriptFrame::is_optimized(JavaScriptStackFrameIterator::frame(it)) {
        Deoptimizer::deoptimize_function(
            function.deref(),
            LazyDeoptimizeReason::Testing,
            StackFrame::lookup_code(JavaScriptStackFrameIterator::frame(it) as *const StackFrame),
        );
    }
    if JSFunction::has_attached_optimized_code(function.arrow().arrow().arrow(), IsolateForSandbox::new(isolate)) {
        Deoptimizer::deoptimize_function(
            function.deref(),
            LazyDeoptimizeReason::Testing,
            JSFunction::code(function.arrow().arrow().arrow(), IsolateForSandbox::new(isolate)),
        );
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_leak_hole(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_leak_hole_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_leak_hole_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(chromium:1445008): once we have multiple different hole values, we
    // could make this function take a number as argument and return the nth hole
    // value, or a random hole if the argument is undefined.
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).the_hole_value().base.base.base)
}

pub unsafe fn runtime_running_in_simulator(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_running_in_simulator_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_running_in_simulator_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base)
}

pub unsafe fn runtime_runtime_evaluate_repl(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_runtime_evaluate_repl_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_runtime_evaluate_repl_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    let source = args.at::<String>(0);
    let mut result = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut result,
        DebugEvaluate::global(isolate, source, EvaluateGlobalMode::Default, REPLMode::Yes)
    );
    result.deref_object()
}

pub unsafe fn runtime_ics_are_enabled(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_ics_are_enabled_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_ics_are_enabled_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(Heap::to_boolean(Isolate::heap_mut(isolate), V8_FLAGS.use_ic.to_value()).base.base)
}

pub unsafe fn runtime_is_concurrent_recompilation_supported(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_concurrent_recompilation_supported_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_concurrent_recompilation_supported_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), Isolate::concurrent_recompilation_enabled(isolate)).base.base,
    )
}

pub unsafe fn runtime_is_atomics_wait_allowed(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_atomics_wait_allowed_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_atomics_wait_allowed_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), Isolate::allow_atomics_wait(isolate)).base.base,
    )
}

pub unsafe fn can_optimize_function(
    target_kind: CodeKind,
    function: DirectHandle<JSFunction>,
    isolate: *mut Isolate,
    is_compiled_scope: *mut IsCompiledScope,
) -> bool {
    // The following conditions were lifted (in part) from the DCHECK inside
    // JSFunction::MarkForOptimization().

    // If function isn't compiled, compile it now.
    if !((*is_compiled_scope).is_compiled()
        || Compiler::compile(isolate, function, ClearExceptionFlag::CLEAR_EXCEPTION, is_compiled_scope))
    {
        if V8_FLAGS.fuzzing.to_value() {
            return false;
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"is_compiled_scope->is_compiled() || Compiler::Compile(isolate, function, Compiler::CLEAR_EXCEPTION, is_compiled_scope)".as_ptr()));
        }
    }
    if matches!(target_kind, CodeKind::TURBOFAN_JS) && !V8_FLAGS.turbofan.to_value() {
        return false;
    }
    if matches!(target_kind, CodeKind::MAGLEV) && !is_maglev_enabled() {
        return false;
    }
    if SharedFunctionInfo::optimization_disabled(
        JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
        target_kind,
    ) {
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
    if !(!JSFunction::is_compiled(function.arrow().arrow().arrow(), IsolateForSandbox::new(isolate))
        || JSFunction::has_available_code_kind(
            function.arrow().arrow().arrow(),
            IsolateForSandbox::new(isolate),
            CodeKind::INTERPRETED_FUNCTION,
        ))
    {
        if V8_FLAGS.fuzzing.to_value() {
            return false;
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"!function->is_compiled(isolate) || function->HasAvailableCodeKind(isolate, CodeKind::INTERPRETED_FUNCTION)".as_ptr()));
        }
    }
    if JSFunction::has_available_code_kind(
        function.arrow().arrow().arrow(),
        IsolateForSandbox::new(isolate),
        target_kind,
    ) || JSFunction::has_available_higher_tier_code_than(
        function.arrow().arrow().arrow(),
        IsolateForSandbox::new(isolate),
        target_kind,
    ) {
        // DCHECK(function->has_attached_optimized_code(isolate) || function->ChecksTieringState(isolate));
        return false;
    }
    true
}

pub unsafe fn optimize_function_on_next_call(
    args: *mut RuntimeArguments,
    isolate: *mut Isolate,
    target_kind: CodeKind,
) -> TaggedObject {
    check_unless_fuzzing!((*args).length() == 1 || (*args).length() == 2, c"args.length() == 1 || args.length() == 2");
    let function_object = DirectHandle::from_handle((*args).at::<Object>(0));
    check_unless_fuzzing!(is_js_function(function_object.deref_object()), c"IsJSFunction(*function_object)");
    let function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(function_object);
    let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(
        JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
        isolate,
    );
    if !can_optimize_function(target_kind, function, isolate, &raw mut is_compiled_scope) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let mut concurrency_mode = ConcurrencyMode::Synchronous;
    if (*args).length() == 2 {
        let type_ = DirectHandle::from_handle((*args).at::<Object>(1));
        check_unless_fuzzing!(is_string(type_.deref_object()), c"IsString(*type)");
        if String::is_one_byte_equal_to(
            cast::<String, Object, _, DirectHandle<String>>(type_).arrow().arrow().arrow(),
            string_view::of(c"concurrent"),
        ) && Isolate::concurrent_recompilation_enabled(isolate)
        {
            concurrency_mode = ConcurrencyMode::Concurrent;
        }
    }
    // This function may not have been lazily compiled yet, even though its shared
    // function has.
    if !JSFunction::is_compiled(function.arrow().arrow().arrow(), IsolateForSandbox::new(isolate)) {
        // DCHECK(function->shared()->has_bytecode_array());
        let mut code = Builtins::code_handle(Isolate::builtins(isolate), builtin::InterpreterEntryTrampoline).deref();
        if SharedFunctionInfo::has_baseline_code(JSFunction::shared(function.arrow().arrow().arrow()).arrow()) {
            code = SharedFunctionInfo::baseline_code(
                JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
                ACQUIRE_LOAD,
            );
        }
        JSFunction::update_code(
            function.arrow().arrow().arrow(),
            isolate,
            code,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    trace_manual_recompile(function.deref(), target_kind, concurrency_mode);
    JSFunction::ensure_feedback_vector(isolate, function, &raw mut is_compiled_scope);
    if ne_value_code_kind(
        &JSFunction::get_active_tier(function.arrow().arrow().arrow(), IsolateForSandbox::new(isolate)),
        &raw const target_kind,
    ) {
        JSFunction::request_optimization(function.arrow().arrow().arrow(), isolate, target_kind, concurrency_mode);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn ensure_compiled_and_feedback_vector(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    is_compiled_scope: *mut IsCompiledScope,
) -> bool {
    IsCompiledScope::assign_move(
        is_compiled_scope,
        &mut SharedFunctionInfo::is_compiled_scope_isolate(
            JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
            isolate,
        ),
    );
    // If function isn't compiled, compile it now.
    if !(*is_compiled_scope).is_compiled() {
        // Check function allows lazy compilation.
        // DCHECK(function->shared()->allows_lazy_compilation());
        if !Compiler::compile(isolate, function, ClearExceptionFlag::CLEAR_EXCEPTION, is_compiled_scope) {
            return false;
        }
    }
    // Ensure function has a feedback vector to hold type feedback for
    // optimization.
    if !SharedFunctionInfo::has_feedback_metadata(JSFunction::shared(function.arrow().arrow().arrow()).arrow()) {
        return false;
    }
    JSFunction::ensure_feedback_vector(isolate, function, is_compiled_scope);
    true
}

pub unsafe fn runtime_compile_baseline(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_compile_baseline_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_compile_baseline_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let function_object = DirectHandle::from_handle(args.at::<Object>(0));
    check_unless_fuzzing!(is_js_function(function_object.deref_object()), c"IsJSFunction(*function_object)");
    let function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(function_object);
    let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(
        JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
        isolate,
    );
    check_unless_fuzzing!(
        SharedFunctionInfo::is_user_java_script(JSFunction::shared(function.arrow().arrow().arrow()).arrow()),
        c"function->shared()->IsUserJavaScript()"
    );
    // First compile the bytecode, if we have to.
    check_unless_fuzzing!(is_compiled_scope.is_compiled() || Compiler::compile(isolate, function, ClearExceptionFlag::CLEAR_EXCEPTION, &raw mut is_compiled_scope), c"is_compiled_scope.is_compiled() || Compiler::Compile(isolate, function, Compiler::CLEAR_EXCEPTION, &is_compiled_scope)");
    check_unless_fuzzing!(
        Compiler::compile_baseline(isolate, function, ClearExceptionFlag::CLEAR_EXCEPTION, &raw mut is_compiled_scope),
        c"Compiler::CompileBaseline( isolate, function, Compiler::CLEAR_EXCEPTION, &is_compiled_scope)"
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

// TODO(v8:7700): Remove this function once we no longer need it to measure
// maglev compile times. For normal tierup, OptimizeMaglevOnNextCall should be
// used instead.

pub unsafe fn runtime_bench_maglev(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(v8:7700): Remove this function once we no longer need it to measure
    // maglev compile times. For normal tierup, OptimizeMaglevOnNextCall should be
    // used instead.

    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bench_maglev_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bench_maglev_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(args.length(), 2);
    let function = args.at::<JSFunction>(0);
    let count = args.smi_value_at(1);
    let mut timer = ElapsedTimer::new();
    ElapsedTimer::start(&raw mut timer);
    let code =
        DirectHandle::from_handle(Maglev::compile(isolate, function, BytecodeOffset::none()).to_handle_checked());
    for _ in 1..count {
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        Maglev::compile(isolate, function, BytecodeOffset::none());
    }
    printf(
        c"Maglev compile time: %g ms!\n".as_ptr(),
        rt::va!(TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer)) / count as f64),
    );
    JSFunction::update_optimized_code(
        function.arrow().arrow(),
        isolate,
        code.deref(),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_bench_turbofan(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bench_turbofan_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bench_turbofan_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(args.length(), 2);
    let function = DirectHandle::from_handle(args.at::<JSFunction>(0));
    let count = args.smi_value_at(1);
    let mut timer = ElapsedTimer::new();
    ElapsedTimer::start(&raw mut timer);
    Compiler::compile_optimized(isolate, function, ConcurrencyMode::Synchronous, CodeKind::TURBOFAN_JS);
    for _ in 1..count {
        Compiler::compile_optimized(isolate, function, ConcurrencyMode::Synchronous, CodeKind::TURBOFAN_JS);
    }
    let compile_time = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer)) / count as f64;
    FactoryBase::<Factory>::new_number_young(Isolate::factory(isolate) as *mut FactoryBase<Factory>, compile_time)
        .deref_2()
        .base
}

pub unsafe fn runtime_active_tier_is_ignition(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_active_tier_is_ignition_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_active_tier_is_ignition_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_function(args.index(0)), c"IsJSFunction(args[0])");
    let function = DirectHandle::from_handle(args.at::<JSFunction>(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(
            Isolate::heap_mut(isolate),
            JSFunction::active_tier_is_ignition(function.arrow().arrow().arrow(), IsolateForSandbox::new(isolate)),
        )
        .base
        .base,
    )
}

pub unsafe fn runtime_active_tier_is_sparkplug(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_active_tier_is_sparkplug_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_active_tier_is_sparkplug_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_function(args.index(0)), c"IsJSFunction(args[0])");
    let function = DirectHandle::from_handle(args.at::<JSFunction>(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(
            Isolate::heap_mut(isolate),
            JSFunction::active_tier_is_baseline(function.arrow().arrow().arrow(), IsolateForSandbox::new(isolate)),
        )
        .base
        .base,
    )
}

pub unsafe fn runtime_active_tier_is_maglev(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_active_tier_is_maglev_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_active_tier_is_maglev_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_function(args.index(0)), c"IsJSFunction(args[0])");
    let function = DirectHandle::from_handle(args.at::<JSFunction>(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(
            Isolate::heap_mut(isolate),
            JSFunction::active_tier_is_maglev(function.arrow().arrow().arrow(), IsolateForSandbox::new(isolate)),
        )
        .base
        .base,
    )
}

pub unsafe fn runtime_active_tier_is_turbofan(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_active_tier_is_turbofan_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_active_tier_is_turbofan_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_function(args.index(0)), c"IsJSFunction(args[0])");
    let function = DirectHandle::from_handle(args.at::<JSFunction>(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(
            Isolate::heap_mut(isolate),
            JSFunction::active_tier_is_turbofan(function.arrow().arrow().arrow(), IsolateForSandbox::new(isolate)),
        )
        .base
        .base,
    )
}

pub unsafe fn runtime_is_sparkplug_enabled(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_sparkplug_enabled_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_sparkplug_enabled_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), V8_FLAGS.sparkplug.to_value()).base.base,
    )
}

pub unsafe fn runtime_is_maglev_enabled(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_maglev_enabled_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_maglev_enabled_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(Heap::to_boolean(Isolate::heap_mut(isolate), is_maglev_enabled()).base.base)
}

pub unsafe fn runtime_is_turbofan_enabled(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_turbofan_enabled_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_turbofan_enabled_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(Heap::to_boolean(Isolate::heap_mut(isolate), V8_FLAGS.turbofan.to_value()).base.base)
}

pub unsafe fn runtime_current_frame_is_turbofan(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_current_frame_is_turbofan_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_current_frame_is_turbofan_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(
            Isolate::heap_mut(isolate),
            JavaScriptFrame::is_turbofan(JavaScriptStackFrameIterator::frame(it)),
        )
        .base
        .base,
    )
}

pub unsafe fn runtime_optimize_maglev_on_next_call(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_optimize_maglev_on_next_call_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_optimize_maglev_on_next_call_impl(
    mut args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    optimize_function_on_next_call(
        &raw mut args,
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // TODO(jgruber): Rename to OptimizeTurbofanOnNextCall.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_optimize_function_on_next_call_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_optimize_function_on_next_call_impl(
    mut args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    optimize_function_on_next_call(
        &raw mut args,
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_exhaust_interrupt_budget_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_exhaust_interrupt_budget_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_function(args.index(0)), c"IsJSFunction(args[0])");
    let function = DirectHandle::from_handle(args.at::<JSFunction>(0));
    if !JSFunction::has_feedback_vector(function.arrow().arrow().arrow()) {
        let mut is_compiled_scope = IsCompiledScope::new();
        check_unless_fuzzing!(
            ensure_compiled_and_feedback_vector(isolate, function, &raw mut is_compiled_scope),
            c"EnsureCompiledAndFeedbackVector(isolate, function, &is_compiled_scope)"
        );
    }
    check_unless_fuzzing!(
        JSFunction::has_feedback_vector(function.arrow().arrow().arrow()),
        c"function->has_feedback_vector()"
    );
    check_unless_fuzzing!(
        SharedFunctionInfo::has_bytecode_array(JSFunction::shared(function.arrow().arrow().arrow()).arrow()),
        c"function->shared()->HasBytecodeArray()"
    );
    JSFunction::set_interrupt_budget(
        function.arrow().arrow().arrow(),
        isolate,
        BudgetModification::Reset,
        optional::<CodeKind>::new_code_kind(),
    );
    FeedbackCell::set_interrupt_budget(JSFunction::raw_feedback_cell(function.arrow().arrow().arrow()).arrow(), 0);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_ensure_feedback_vector_for_function(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_ensure_feedback_vector_for_function_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_ensure_feedback_vector_for_function_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_function(args.index(0)), c"IsJSFunction(args[0])");
    let function = DirectHandle::from_handle(args.at::<JSFunction>(0));
    if JSFunction::has_feedback_vector(function.arrow().arrow().arrow()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let mut is_compiled_scope = IsCompiledScope::new();
    ensure_compiled_and_feedback_vector(isolate, function, &raw mut is_compiled_scope);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_prepare_function_for_optimization(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_prepare_function_for_optimization_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_prepare_function_for_optimization_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1 || args.length() == 2, c"args.length() == 1 || args.length() == 2");
    check_unless_fuzzing!(is_js_function(args.index(0)), c"IsJSFunction(args[0])");
    let function = DirectHandle::from_handle(args.at::<JSFunction>(0));
    let mut is_compiled_scope = IsCompiledScope::new();
    check_unless_fuzzing!(
        ensure_compiled_and_feedback_vector(isolate, function, &raw mut is_compiled_scope),
        c"EnsureCompiledAndFeedbackVector(isolate, function, &is_compiled_scope)"
    );
    // If optimization is disabled for the function, return without marking it for
    // manual optimization
    if SharedFunctionInfo::all_optimization_disabled(JSFunction::shared(function.arrow().arrow().arrow()).arrow()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // Hold onto the bytecode array between marking and optimization to ensure
    // it's not flushed.
    ManualOptimizationTable::mark_function_for_manual_optimization(isolate, function, &raw mut is_compiled_scope);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn finalize_optimization(isolate: *mut Isolate) {
    rt::dcheck!(Isolate::concurrent_recompilation_enabled(isolate));
    Isolate::wait_for_concurrent_optimization_jobs(isolate);
    OptimizingCompileDispatcher::install_optimized_functions(Isolate::optimizing_compile_dispatcher(isolate));
    OptimizingCompileDispatcher::set_finalize(Isolate::optimizing_compile_dispatcher(isolate), true);
    if MaglevConcurrentDispatcher::is_enabled(Isolate::maglev_concurrent_dispatcher(isolate)) {
        MaglevConcurrentDispatcher::finalize_finished_jobs(Isolate::maglev_concurrent_dispatcher(isolate));
    }
}

pub unsafe fn offset_of_next_jump_loop(
    isolate: *mut Isolate,
    bytecode_array: Handle<BytecodeArray>,
    current_offset: i32,
) -> BytecodeOffset {
    rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, current_offset));
    // First, look for a loop that contains the current bytecode offset.
    while !BytecodeArrayIterator::done(it) {
        'next: {
            if !matches!(BytecodeArrayIterator::current_bytecode(it), Bytecode::JumpLoop) {
                break 'next;
            }
            if !is_in_range(
                current_offset,
                BytecodeArrayIterator::get_jump_target_offset(it),
                BytecodeArrayIterator::current_offset(it),
            ) {
                break 'next;
            }
            return BytecodeOffset::new(BytecodeArrayIterator::current_offset(it));
        }
        BytecodeArrayIterator::advance(it);
    }
    // Fall back to any loop after the current offset.
    BytecodeArrayIterator::set_offset(it, current_offset);
    while !BytecodeArrayIterator::done(it) {
        if matches!(BytecodeArrayIterator::current_bytecode(it), Bytecode::JumpLoop) {
            return BytecodeOffset::new(BytecodeArrayIterator::current_offset(it));
        }
        BytecodeArrayIterator::advance(it);
    }
    BytecodeOffset::none()
}

pub unsafe fn runtime_optimize_osr(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_optimize_osr_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_optimize_osr_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut function = DirectHandle::<JSFunction>::new();
    // The optional parameter determines the frame being targeted.
    let mut stack_depth: i32 = 0;
    if args.length() == 1 {
        check_unless_fuzzing!(is_smi_object(args.index(0)), c"IsSmi(args[0])");
        stack_depth = args.smi_value_at(0);
    }
    // Find the JavaScript function on the top of the stack.
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    while !JavaScriptStackFrameIterator::done(it) && {
        let v = stack_depth;
        stack_depth = v.wrapping_sub(1);
        v
    } != 0
    {
        JavaScriptStackFrameIterator::advance(it);
    }
    if !JavaScriptStackFrameIterator::done(it) {
        if JavaScriptFrame::is_turbofan(JavaScriptStackFrameIterator::frame(it)) {
            if V8_FLAGS.trace_osr.to_value() {
                rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
                printf_io_file(
                    CodeTracerScope::file(&raw const scope),
                    c"[OSR - %%OptimizeOsr failed because the current function could not be found.]\n".as_ptr(),
                    rt::va!(),
                );
            }
            // This can happen if %OptimizeOsr is in inlined function.
            return TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
            );
        } else if StackFrame::is_maglev(JavaScriptStackFrameIterator::frame(it) as *const StackFrame) {
            function = MaglevFrame::get_innermost_function(MaglevFrame::cast(
                JavaScriptStackFrameIterator::frame(it) as *mut StackFrame
            ));
        } else {
            function = direct_handle_tagged::<JSFunction, Tagged<JSFunction>>(
                JavaScriptFrame::function(JavaScriptStackFrameIterator::frame(it)),
                isolate,
            );
        }
    }
    check_unless_fuzzing!(!function.is_null(), c"!function.is_null()");
    if (!V8_FLAGS.turbofan.to_value() && !is_maglev_enabled())
        || (!V8_FLAGS.use_osr.to_value() && !is_maglev_osr_enabled())
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    check_unless_fuzzing!(
        SharedFunctionInfo::allows_lazy_compilation(JSFunction::shared(function.arrow().arrow().arrow()).arrow()),
        c"function->shared()->allows_lazy_compilation()"
    );
    check_unless_fuzzing!(
        !SharedFunctionInfo::all_optimization_disabled(JSFunction::shared(function.arrow().arrow().arrow()).arrow()),
        c"!function->shared()->all_optimization_disabled()"
    );
    if !V8_FLAGS.fuzzing.to_value()
        && !ManualOptimizationTable::is_marked_for_manual_optimization(isolate, function.deref())
    {
        printf(c"Warning: Function ".as_ptr(), rt::va!());
        short_print(function.deref().base.base, *stdout.p());
        printf(
            c" might have to be prepared for optimization with %%PrepareFunctionForOptimization before  %%OptimizeOsr"
                .as_ptr(),
            rt::va!(),
        );
    }
    if JSFunction::has_available_optimized_code(function.arrow().arrow().arrow(), IsolateForSandbox::new(isolate))
        && (!Code::is_maglevved(
            JSFunction::code(function.arrow().arrow().arrow(), IsolateForSandbox::new(isolate)).arrow(),
        ) || V8_FLAGS.osr_from_maglev.to_value() == 0)
    {
        // DCHECK(function->has_attached_optimized_code(isolate) || function->ChecksTieringState(isolate));
        // If function is already optimized, return.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    if !JavaScriptFrame::is_unoptimized(JavaScriptStackFrameIterator::frame(it))
        && (!StackFrame::is_maglev(JavaScriptStackFrameIterator::frame(it) as *const StackFrame)
            || V8_FLAGS.osr_from_maglev.to_value() == 0)
    {
        // Nothing to be done.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(
        JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
        isolate,
    );
    JSFunction::ensure_feedback_vector(isolate, function, &raw mut is_compiled_scope);
    TieringManager::request_osr_at_next_opportunity(Isolate::tiering_manager(isolate), function.deref());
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
    let concurrent_osr = Isolate::concurrent_recompilation_enabled(isolate) && V8_FLAGS.concurrent_osr.to_value();
    let mut is_maglev = false;
    if StackFrame::is_maglev(JavaScriptStackFrameIterator::frame(it) as *const StackFrame) || concurrent_osr {
        let osr_offset: BytecodeOffset;
        if JavaScriptFrame::is_unoptimized(JavaScriptStackFrameIterator::frame(it)) {
            let frame = UnoptimizedJSFrame::cast_mut(JavaScriptStackFrameIterator::frame(it) as *mut StackFrame);
            let bytecode_array = Handle::with_object(UnoptimizedJSFrame::get_bytecode_array(frame), isolate);
            let current_offset = UnoptimizedJSFrame::get_bytecode_offset(frame);
            osr_offset = offset_of_next_jump_loop(isolate, bytecode_array, current_offset);
        } else {
            let frame = MaglevFrame::cast(JavaScriptStackFrameIterator::frame(it) as *mut StackFrame);
            let bytecode_array = Handle::with_object(
                SharedFunctionInfo::get_bytecode_array_isolate(
                    JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
                    isolate,
                ),
                isolate,
            );
            let current_offset = MaglevFrame::get_bytecode_offset_for_osr(frame);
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
            if is_maglev_osr_enabled()
                && !StackFrame::is_maglev(JavaScriptStackFrameIterator::frame(it) as *const StackFrame)
            {
                CodeKind::MAGLEV
            } else {
                CodeKind::TURBOFAN_JS
            },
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
            FeedbackVector::set_osr_urgency(
                JSFunction::feedback_vector(function.arrow().arrow().arrow()).arrow(),
                FeedbackVector::MAX_OSR_URGENCY,
            );
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_baseline_osr(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_baseline_osr_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_baseline_osr_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Find the JavaScript function on the top of the stack.
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    let function =
        DirectHandle::with_object(JavaScriptFrame::function(JavaScriptStackFrameIterator::frame(it)), isolate);
    check_unless_fuzzing!(!function.is_null(), c"!function.is_null()");
    if !V8_FLAGS.sparkplug.to_value() || !V8_FLAGS.use_osr.to_value() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    if !JavaScriptFrame::is_unoptimized(JavaScriptStackFrameIterator::frame(it)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(
        JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
        isolate,
    );
    Compiler::compile_baseline(isolate, function, ClearExceptionFlag::CLEAR_EXCEPTION, &raw mut is_compiled_scope);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_disable_eager_inlining(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_disable_eager_inlining_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_disable_eager_inlining_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let function_object = args.at::<Object>(0);
    check_unless_fuzzing!(is_js_function(function_object.deref_object()), c"IsJSFunction(*function_object)");
    let function = cast::<JSFunction, Object, _, Handle<JSFunction>>(function_object);
    ManualOptimizationTable::mark_function_for_disabled_eager_inlining(isolate, DirectHandle::from_handle(function));
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_never_optimize_function(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_never_optimize_function_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_never_optimize_function_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let function_object = args.at::<Object>(0);
    check_unless_fuzzing!(is_js_function(function_object.deref_object()), c"IsJSFunction(*function_object)");
    let function = cast::<JSFunction, Object, _, Handle<JSFunction>>(function_object);
    let sfi = DirectHandle::with_object(JSFunction::shared(function.arrow().arrow()), isolate);
    check_unless_fuzzing!(
        !SharedFunctionInfo::has_wasm_function_data(sfi.arrow().arrow().arrow(), IsolateForSandbox::new(isolate)),
        c"!sfi->HasWasmFunctionData(isolate)"
    );
    let code_kind = AbstractCode::kind(SharedFunctionInfo::abstract_code(sfi.arrow().arrow().arrow(), isolate).arrow());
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
    if !Isolate::lazy_compile_dispatcher(isolate).is_null()
        && LazyCompileDispatcher::is_enqueued(Isolate::lazy_compile_dispatcher(isolate), sfi)
    {
        LazyCompileDispatcher::finish_now(Isolate::lazy_compile_dispatcher(isolate), sfi);
    }
    SharedFunctionInfo::disable_optimization(sfi.arrow().arrow().arrow(), isolate, BailoutReason::NeverOptimize);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_get_optimization_status(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_optimization_status_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_optimization_status_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(args.length(), 1);
    let mut status: i32 = 0;
    if V8_FLAGS.lite_mode.to_value() || V8_FLAGS.jitless.to_value() || !true {
        // These modes cannot optimize. Unit tests should handle these the same
        // way.
        status |= optimization_status::LITE_MODE;
    }
    if !Isolate::use_optimizer(isolate) {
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
    let function_object = args.at::<Object>(0);
    if is_undefined_object(function_object.deref_object()) {
        return TaggedObject::from_tagged_impl(Smi::from_int(status).base);
    }
    check_unless_fuzzing!(is_js_function(function_object.deref_object()), c"IsJSFunction(*function_object)");
    let function = cast::<JSFunction, Object, _, Handle<JSFunction>>(function_object);
    status |= optimization_status::IS_FUNCTION;
    if JSFunction::has_feedback_vector(function.arrow().arrow()) {
        if JSFunction::tiering_in_progress(function.arrow().arrow()) {
            status |= optimization_status::OPTIMIZING_CONCURRENTLY;
        } else if eq_value_code_kind(
            &JSFunction::get_requested_optimization_if_any(
                function.arrow().arrow(),
                isolate,
                ConcurrencyMode::Concurrent,
            ),
            &CodeKind::MAGLEV,
        ) {
            status |= optimization_status::MARKED_FOR_CONCURRENT_MAGLEV_OPTIMIZATION;
        } else if eq_value_code_kind(
            &JSFunction::get_requested_optimization_if_any(
                function.arrow().arrow(),
                isolate,
                ConcurrencyMode::Synchronous,
            ),
            &CodeKind::MAGLEV,
        ) {
            status |= optimization_status::MARKED_FOR_MAGLEV_OPTIMIZATION;
        } else if eq_value_code_kind(
            &JSFunction::get_requested_optimization_if_any(
                function.arrow().arrow(),
                isolate,
                ConcurrencyMode::Concurrent,
            ),
            &CodeKind::TURBOFAN_JS,
        ) {
            status |= optimization_status::MARKED_FOR_CONCURRENT_OPTIMIZATION;
        } else if eq_value_code_kind(
            &JSFunction::get_requested_optimization_if_any(
                function.arrow().arrow(),
                isolate,
                ConcurrencyMode::Synchronous,
            ),
            &CodeKind::TURBOFAN_JS,
        ) {
            status |= optimization_status::MARKED_FOR_OPTIMIZATION;
        }
    }
    if JSFunction::has_attached_optimized_code(function.arrow().arrow(), IsolateForSandbox::new(isolate)) {
        let code = JSFunction::code(function.arrow().arrow(), IsolateForSandbox::new(isolate));
        if Code::marked_for_deoptimization(code.arrow()) {
            status |= optimization_status::MARKED_FOR_DEOPTIMIZATION;
        } else {
            status |= optimization_status::OPTIMIZED;
        }
        if Code::is_maglevved(code.arrow()) {
            status |= optimization_status::MAGLEVVED;
        } else if Code::is_turbofanned(code.arrow()) {
            status |= optimization_status::TURBO_FANNED;
        }
    }
    if JSFunction::has_attached_code_kind(function.arrow().arrow(), IsolateForSandbox::new(isolate), CodeKind::BASELINE)
    {
        status |= optimization_status::BASELINE;
    }
    if JSFunction::active_tier_is_ignition(function.arrow().arrow(), IsolateForSandbox::new(isolate)) {
        status |= optimization_status::INTERPRETED;
    }
    if !JSFunction::is_compiled(function.arrow().arrow(), IsolateForSandbox::new(isolate)) {
        status |= optimization_status::IS_LAZY;
    }
    // Additionally, detect activations of this frame on the stack, and report the
    // status of the topmost frame.
    let mut frame: *mut JavaScriptFrame = ptr::null_mut();
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    while !JavaScriptStackFrameIterator::done(it) {
        if JavaScriptFrame::function(JavaScriptStackFrameIterator::frame(it)).base.base.eq(function.deref().base.base) {
            frame = JavaScriptStackFrameIterator::frame(it);
            break;
        }
        JavaScriptStackFrameIterator::advance(it);
    }
    if !frame.is_null() {
        status |= optimization_status::IS_EXECUTING;
        if JavaScriptFrame::is_turbofan(frame) {
            status |= optimization_status::TOPMOST_FRAME_IS_TURBO_FANNED;
        } else if StackFrame::is_interpreted(frame as *const StackFrame) {
            status |= optimization_status::TOPMOST_FRAME_IS_INTERPRETED;
        } else if StackFrame::is_baseline(frame as *const StackFrame) {
            status |= optimization_status::TOPMOST_FRAME_IS_BASELINE;
        } else if StackFrame::is_maglev(frame as *const StackFrame) {
            status |= optimization_status::TOPMOST_FRAME_IS_MAGLEV;
        }
    }
    TaggedObject::from_tagged_impl(Smi::from_int(status).base)
}

pub unsafe fn runtime_get_function_for_current_frame(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_function_for_current_frame_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_function_for_current_frame_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // This isn't exposed to fuzzers so doesn't need to handle invalid arguments.
    // DCHECK_EQ(args.length(), 0);
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    rt::dcheck!(!JavaScriptStackFrameIterator::done(it));
    TaggedObject::from_tagged_impl(JavaScriptFrame::function(JavaScriptStackFrameIterator::frame(it)).base.base)
}

pub unsafe fn runtime_disable_optimization_finalization(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_disable_optimization_finalization_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_disable_optimization_finalization_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    if Isolate::concurrent_recompilation_enabled(isolate) {
        OptimizingCompileDispatcher::wait_until_compilation_jobs_done(Isolate::optimizing_compile_dispatcher(isolate));
        OptimizingCompileDispatcher::install_optimized_functions(Isolate::optimizing_compile_dispatcher(isolate));
        StackGuard::clear_install_code(Isolate::stack_guard(isolate));
        OptimizingCompileDispatcher::set_finalize(Isolate::optimizing_compile_dispatcher(isolate), false);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wait_for_background_optimization(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wait_for_background_optimization_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wait_for_background_optimization_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    Isolate::wait_for_concurrent_optimization_jobs(isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_finalize_optimization(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_finalize_optimization_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_finalize_optimization_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if Isolate::concurrent_recompilation_enabled(isolate) {
        finalize_optimization(isolate);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_force_flush(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_force_flush_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_force_flush_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let function_object = args.at::<Object>(0);
    check_unless_fuzzing!(is_js_function(function_object.deref_object()), c"IsJSFunction(*function_object)");
    let function = cast::<JSFunction, Object, _, Handle<JSFunction>>(function_object);
    let sfi = JSFunction::shared(function.arrow().arrow());
    // Don't try to flush functions that cannot be flushed.
    check_unless_fuzzing!(
        SharedFunctionInfo::can_discard_compiled(sfi.arrow(), ptr::null_mut()),
        c"sfi->CanDiscardCompiled()"
    );
    // Don't flush functions that are active on the stack.
    {
        rt::local!(frame_it = JavaScriptStackFrameIterator::construct(isolate));
        while !JavaScriptStackFrameIterator::done(frame_it) {
            {
                rt::scoped!(VectorSharedFunctionInfoTagged, infos = VectorSharedFunctionInfoTagged::new());
                JavaScriptFrame::dyn_get_functions(JavaScriptStackFrameIterator::frame(frame_it), &raw mut infos);
                let range = reversed::<_, __wrap_iter<*mut Tagged<SharedFunctionInfo>>, _>(&raw mut infos);
                let mut begin = range.begin();
                let end = range.end();
                while ne_wrap_iter(begin, end) {
                    let info = *begin.deref_2::<*mut Tagged<SharedFunctionInfo>, 0>();
                    check_unless_fuzzing!(info.base.base.ne(sfi.base.base), c"info != sfi");
                    reverse_iterator::inc(&raw mut begin);
                }
            }
            JavaScriptStackFrameIterator::advance(frame_it);
        }
    }
    SharedFunctionInfo::discard_compiled(
        isolate,
        direct_handle_tagged::<SharedFunctionInfo, Tagged<SharedFunctionInfo>>(sfi, isolate),
    );
    JSFunction::reset_if_code_flushed(
        function.arrow().arrow(),
        isolate,
        &mut rt::scoped(OptionalFnFunction_4::from_nullopt_t(NULLOPT)).0,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn return_null(info: *const FunctionCallbackInfo<Value>) {
    rt::dcheck!(validate_callback_info_value(info));
    ReturnValue::<Value>::set_null(&mut FunctionCallbackInfo::<Value>::get_return_value(info));
}

pub unsafe fn runtime_get_undetectable(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_undetectable_impl(args, isolate).base.ptr()
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn runtime_get_undetectable_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let v8_isolate = isolate as *mut v8_isolate::Isolate;
    let desc = ObjectTemplate::make(v8_isolate, Local::new());
    ObjectTemplate::mark_as_undetectable(Local::arrow(&raw const desc));
    ObjectTemplate::set_call_as_function_handler(Local::arrow(&raw const desc), Some(return_null), Local::new());
    let obj = MaybeLocal::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::arrow(&raw const desc),
        v8_isolate::Isolate::get_current_context(v8_isolate),
    ));
    TaggedObject::from_tagged_impl(Utils::open_direct_handle_object(Local::deref(&raw const obj)).deref().base.base)
}

/// Does globalThis[target_function_name](...args).
pub unsafe fn call_as_function(info: *const FunctionCallbackInfo<Value>) {
    rt::dcheck!(validate_callback_info_value(info));
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    let context = v8_isolate::Isolate::get_current_context(isolate);
    let global = Context::global(Local::arrow(&raw const context));
    let target_function_name = FunctionCallbackInfo::<Value>::data_v2(info).as_value().as_string();
    let mut result = Local::<Value>::new();
    if !MaybeLocal::to_local(
        &v8_object::Object::get(Local::arrow(&raw const global), context, Local::from_local(target_function_name)),
        &raw mut result,
    ) {
        return;
    }
    if !Value::is_function(Local::arrow(&raw const result)) {
        v8_isolate::Isolate::throw_error::<32, _>(isolate, rt::literal(b"Target function is not callable\0"));
        return;
    }
    let target = result.as_function();
    let argc = FunctionCallbackInfo::<Value>::length(info);
    rt::scoped!(LocalVector<Value>, args = LocalVector::<Value>::with_n(isolate, argc as usize));
    for i in 0..argc {
        *LocalVector::index(&raw mut args, i as usize) = FunctionCallbackInfo::<Value>::index(info, i);
    }
    let mut result = Local::<Value>::new();
    if !MaybeLocal::to_local(
        &Function::call(
            Local::arrow(&raw const target),
            context,
            Local::from_local_object(FunctionCallbackInfo::<Value>::this_(info)),
            argc,
            LocalVector::data(&raw mut args),
        ),
        &raw mut result,
    ) {
        return;
    }
    ReturnValue::set_local(&mut FunctionCallbackInfo::<Value>::get_return_value(info), result);
}

pub unsafe fn runtime_get_abstract_module_source(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_abstract_module_source_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_abstract_module_source_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // This isn't exposed to fuzzers. Crash if the native context is been
    // modified.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let abstract_module_source_function = contexts::Context::abstract_module_source_function(
        Isolate::native_context(isolate).arrow().arrow() as *const contexts::Context,
    );
    check!(
        is_js_function_heap_object(abstract_module_source_function.base),
        c"IsJSFunction(abstract_module_source_function)"
    );
    TaggedObject::from_tagged_impl(abstract_module_source_function.base.base)
}

/// Returns a callable object which redirects [[Call]] requests to
/// globalThis[target_function_name] function.
pub unsafe fn runtime_get_callable(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Returns a callable object which redirects [[Call]] requests to
    // globalThis[target_function_name] function.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_callable_impl(args, isolate).base.ptr()
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn runtime_get_callable_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let target_function_name = DirectHandle::from_handle(args.at::<String>(0));
    let v8_isolate = isolate as *mut v8_isolate::Isolate;
    let t = FunctionTemplate::make(
        v8_isolate,
        None,
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        ptr::null(),
        0,
        0,
        0,
    );
    let instance_template = FunctionTemplate::instance_template(Local::arrow(&raw const t));
    ObjectTemplate::set_call_as_function_handler(
        Local::arrow(&raw const instance_template),
        Some(call_as_function),
        Local::from_local(Utils::to_local_string(target_function_name)),
    );
    v8_isolate::Isolate::get_current_context(v8_isolate);
    let instance = MaybeLocal::to_local_checked(&mut Function::new_instance(
        Local::arrow(&MaybeLocal::to_local_checked(&mut FunctionTemplate::get_function(
            Local::arrow(&raw const t),
            v8_isolate::Isolate::get_current_context(v8_isolate),
        ))),
        v8_isolate::Isolate::get_current_context(v8_isolate),
    ));
    TaggedObject::from_tagged_impl(
        Utils::open_direct_handle_object(Local::deref(&raw const instance)).deref().base.base,
    )
}

pub unsafe fn runtime_clear_function_feedback(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_clear_function_feedback_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_clear_function_feedback_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // This isn't exposed to fuzzers so doesn't need to handle invalid arguments.
    // DCHECK_EQ(args.length(), 1);
    let function = DirectHandle::from_handle(args.at::<JSFunction>(0));
    JSFunction::clear_all_type_feedback_info_for_testing(function.arrow().arrow().arrow(), isolate);
    // Typically tests use this function to start from scratch. Thus, we should
    // also clear tiering requests.
    JSFunction::reset_tiering_requests(function.arrow().arrow().arrow(), isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_notify_context_disposed(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_notify_context_disposed_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_notify_context_disposed_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Heap::notify_context_disposed(Isolate::heap_mut(isolate), true);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_set_allocation_timeout(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_allocation_timeout_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_allocation_timeout_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 2 || args.length() == 3, c"args.length() == 2 || args.length() == 3");
    if !is_number(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsNumber(args[0])".as_ptr()));
        }
    }
    let mut interval: i32 = 0;
    if !Object::to_int32_object(args.index(0), &raw mut interval) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"Object::ToInt32(args[0], &interval)".as_ptr()));
        }
    }
    HeapAllocator::set_allocation_gc_interval(interval);
    if !is_number(args.index(1)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsNumber(args[1])".as_ptr()));
        }
    }
    let mut timeout: i32 = 0;
    if !Object::to_int32_object(args.index(1), &raw mut timeout) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"Object::ToInt32(args[1], &timeout)".as_ptr()));
        }
    }
    Heap::set_allocation_timeout(Isolate::heap_mut(isolate), timeout);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_set_dispatch_table_gc_interval(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_dispatch_table_gc_interval_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_dispatch_table_gc_interval_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    if !is_number(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsNumber(args[0])".as_ptr()));
        }
    }
    let mut interval: i32 = 0;
    if !Object::to_int32_object(args.index(0), &raw mut interval) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"Object::ToInt32(args[0], &interval)".as_ptr()));
        }
    }
    Heap::set_dispatch_table_gc_interval(Isolate::heap_mut(isolate), interval);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn fixed_array_len_from_size(size: i32) -> i32 {
    (size.wrapping_sub(FixedArray::offset_of_data_start_fixed_array()) / TAGGED_SIZE)
        .min(FixedArray::MAX_REGULAR_LENGTH)
}

pub unsafe fn fill_up_one_new_space_page(isolate: *mut Isolate, heap: *mut Heap, space: *mut SemiSpaceNewSpace) {
    Heap::free_main_thread_linear_allocation_areas(heap);
    rt::object!(pause_observers = PauseAllocationObserversScope::construct(heap));
    while SemiSpaceNewSpace::get_space_remaining_on_current_page_for_testing(space) > 0 {
        let mut space_remaining = SemiSpaceNewSpace::get_space_remaining_on_current_page_for_testing(space);
        let length = fixed_array_len_from_size(space_remaining);
        if length > 0 {
            let padding = DirectHandle::from_handle(FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length as u32,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            // DCHECK(heap->new_space()->Contains(*padding));
            space_remaining =
                space_remaining.wrapping_sub(HeapObject::size(padding.arrow().arrow().arrow() as *const HeapObject));
        } else {
            // Not enough room to create another fixed array. Create a filler instead.
            SemiSpaceNewSpace::fill_current_page_for_testing(space);
        }
        Heap::free_main_thread_linear_allocation_areas(heap);
    }
}

pub unsafe fn runtime_simulate_newspace_full(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_simulate_newspace_full_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_simulate_newspace_full_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if FlagValues::SINGLE_GENERATION.to_value() {
        printf(c"Warning: %%SimulateNewspaceFull does nothing in single-generation mode\n".as_ptr(), rt::va!());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap = Isolate::heap_mut(isolate);
    Heap::free_main_thread_linear_allocation_areas(heap);
    let _always_allocate = rt::scoped(AlwaysAllocateScopeForTesting::new(heap));
    if V8_FLAGS.minor_ms.to_value() {
        if Heap::minor_sweeping_in_progress(heap) {
            Heap::ensure_young_sweeping_completed(heap);
        }
        let space = PagedNewSpace::paged_space_mut(Heap::paged_new_space(heap));
        PagedSpaceForNewSpace::allocate_page_up_to_capacity_for_testing(space);
        PagedSpaceBase::reset_free_list(space as *mut PagedSpaceBase);
    } else {
        let space = Heap::semi_space_new_space(heap);
        loop {
            fill_up_one_new_space_page(isolate, heap, space);
            if !SemiSpaceNewSpace::add_fresh_page(space) {
                break;
            }
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_schedule_gc_in_stack_check(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_schedule_gc_in_stack_check_impl(args, isolate).base.ptr()
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn runtime_schedule_gc_in_stack_check_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    Isolate::request_interrupt(
        isolate,
        Some(|isolate: *mut v8_isolate::Isolate, _: *mut rt::c_void| {
            v8_isolate::Isolate::request_garbage_collection_for_testing(
                isolate,
                GarbageCollectionType::FullGarbageCollection,
            );
        }),
        ptr::null_mut(),
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_take_heap_snapshot(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_take_heap_snapshot_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_take_heap_snapshot_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if V8_FLAGS.fuzzing.to_value() {
        // We don't want to create snapshots in fuzzers.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    rt::scoped!(string, filename = string::with_value(c"heap.heapsnapshot".as_ptr(), rt::zeroed!(allocator<i8>)));
    if args.length() >= 1 {
        let _hs = rt::scoped(HandleScope::new(isolate));
        let filename_as_js_string = DirectHandle::from_handle(args.at::<String>(0));
        rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, buffer = String::to_c_string(filename_as_js_string.arrow().arrow().arrow(), ptr::null_mut()));
        string::assign_move(
            &raw mut filename,
            &mut rt::scoped(string::with_value(buffer.get(), rt::zeroed!(allocator<i8>))).0,
        );
    }
    let heap_profiler = Heap::heap_profiler(Isolate::heap_mut(isolate));
    HeapProfiler::take_snapshot_to_file(
        heap_profiler,
        HeapProfiler::get_default_heap_snapshot_options_for_testing_usage(),
        &mut rt::scoped(string::new_copy(&raw const filename)).0,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn debug_print_impl(
    maybe_object: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    os: *mut ostream,
) {
    if maybe_object.base.is_cleared_weak() {
        print_str(os, c"[weak cleared]".as_ptr());
    } else {
        let object = maybe_object.base.get_heap_object_or_smi();
        let weak = maybe_object.base.is_weak_weak();
        if weak {
            print_str(os, c"[weak] ".as_ptr());
        }
        // short_print is available in release mode. Print is not.
        print_brief(os, &Brief::new(object.base));
    }
    ostream::shl(os, Some(endl));
}

pub unsafe fn runtime_debug_print(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_print_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_print_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() == 0 {
        // This runtime method has variable number of arguments, but if there is no
        // argument, undefined behavior may happen.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // This is exposed to tests / fuzzers; handle variable arguments gracefully.
    let p = rt::operator_new(size_of::<StdoutStream>()) as *mut StdoutStream;
    StdoutStream::construct(p);
    rt::scoped!(unique_ptr<ostream, default_delete<ostream>>, output_stream = unique_ptr::<ostream, default_delete<ostream>>::with_ptr(p as *mut ostream));
    if args.length() >= 2 {
        // Args: object, stream.
        if is_smi_object(args.index(1)) {
            let output_int = cast::<Smi, Object, _, TaggedSmi>(args.index(1)).value();
            if output_int == fileno(*stderr.p()) {
                let p_2 = rt::operator_new(size_of::<StderrStream>()) as *mut StderrStream;
                StderrStream::construct(p_2);
                unique_ptr::<ostream, default_delete<ostream>>::reset_ostream(
                    &raw mut output_stream,
                    p_2 as *mut ostream,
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

pub unsafe fn runtime_debug_print_generic(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_print_generic_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_print_generic_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // Args are: prefix, value_format,
    //   smi:0, smi:0, smi:0, tagged            - if value_format is kTagged
    //   <bits 63-48>, <bits 47-32>, <bits 31-16>, <bits 15-0>,  - otherwise
    // stream.

    check_unless_fuzzing!(args.length() == 2 + 5, c"args.length() == 2 + kNum16BitChunks + 1");
    check_unless_fuzzing!(is_smi_object(args.index(1)), c"IsSmi(args[1])");
    let value_type = DebugPrintValueType::from_raw(cast::<Smi, Object, _, TaggedSmi>(args.index(1)).value() as u16);
    check_unless_fuzzing!(is_smi_object(args.index(6)), c"IsSmi(args[6])");
    let stream_int = cast::<Smi, Object, _, TaggedSmi>(args.index(6)).value();
    let output_stream: *mut IOFILE = if stream_int == fileno(*stderr.p()) { *stderr.p() } else { *stdout.p() };
    if is_string(args.index(0)) {
        let prefix = cast::<String, Object, _, Tagged<String>>(args.index(0));
        rt::object!(stream = StringCharacterStream::construct(prefix, 0));
        while StringCharacterStream::has_more(stream) {
            let character = StringCharacterStream::get_next(stream);
            printf_io_file(output_stream, c"%c".as_ptr(), rt::va!(character as i32));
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
            printf_io_file(output_stream, c"0x%x\n".as_ptr(), rt::va!(value as u32));
        }
        DebugPrintValueType::Word64 => {
            printf_io_file(output_stream, c"0x%lx\n".as_ptr(), rt::va!(value));
        }
        DebugPrintValueType::Float32 => {
            let f = bit_cast::<f32, _>(&(value as u32));
            if isnan(f) {
                printf_io_file(output_stream, c"%g (0x%x)\n".as_ptr(), rt::va!(f as f64, value as u32));
            } else {
                printf_io_file(output_stream, c"%.20g\n".as_ptr(), rt::va!(f as f64));
            }
        }
        DebugPrintValueType::Float64 => {
            let d = bit_cast::<f64, _>(&raw const value);
            if isnan_f64(d) {
                printf_io_file(output_stream, c"%g (0x%lx)\n".as_ptr(), rt::va!(d, value));
            } else {
                printf_io_file(output_stream, c"%.20g\n".as_ptr(), rt::va!(d));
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
                while StringCharacterStream::has_more(stream) {
                    let character = StringCharacterStream::get_next(stream);
                    printf_io_file(output_stream, c"%c".as_ptr(), rt::va!(character as i32));
                }
                printf_io_file(output_stream, c"\n".as_ptr(), rt::va!());
                fflush(output_stream);
            } else {
                let maybe_object = TaggedUnion::<
                    MaybeObject,
                    TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
                >::from_tagged_object(tagged);
                rt::object!(fstream = OFStream::construct(output_stream));
                debug_print_impl(maybe_object, fstream as *mut ostream);
            }
        }
    }
    fflush(output_stream);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub const NUM16_BIT_CHUNKS: i32 = 4;

pub unsafe fn runtime_debug_print_ptr(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_print_ptr_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_print_ptr_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // This isn't exposed to fuzzers so doesn't need to handle invalid arguments.
    // DCHECK_EQ(args.length(), 1);
    rt::object!(os = StdoutStream::construct());
    let maybe_object =
        TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr(
            *args.address_of_arg_at(0),
        );
    if !maybe_object.base.is_cleared_weak() {
        let object = maybe_object.base.get_heap_object_or_smi();
        let mut pointer: usize = 0;
        if Object::to_integer_index(object, &raw mut pointer) {
            let from_pointer =
                TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr(
                    pointer,
                );
            debug_print_impl(from_pointer, os as *mut ostream);
        }
    }
    // We don't allow the converted pointer to leak out to JavaScript.
    args.index(0)
}

pub unsafe fn runtime_debug_print_word(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_print_word_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_print_word_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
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
    if !is_smi_object(args.index(4)) || cast::<Smi, Object, _, TaggedSmi>(args.index(4)).value() == fileno(*stderr.p())
    {
        rt::object!(os = StderrStream::construct());
        ostream::shl(
            ostream::shl_2(
                ostream::shl_usize(ostream::shl_2(print_str(os as *mut ostream, c"0x".as_ptr()), Some(hex)), value),
                Some(dec),
            ),
            Some(endl),
        );
    } else {
        rt::object!(os = StdoutStream::construct());
        ostream::shl(
            ostream::shl_2(
                ostream::shl_usize(ostream::shl_2(print_str(os as *mut ostream, c"0x".as_ptr()), Some(hex)), value),
                Some(dec),
            ),
            Some(endl),
        );
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub const RUNTIME_DEBUG_PRINT_WORD_IMPL_NUM16_BIT_CHUNKS: i32 = 4;

pub unsafe fn runtime_debug_print_float(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_print_float_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_print_float_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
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
    if !is_smi_object(args.index(4)) || cast::<Smi, Object, _, TaggedSmi>(args.index(4)).value() == fileno(*stderr.p())
    {
        rt::object!(os = StderrStream::construct());
        let precision = ios_base::precision(rt::virtual_base_const::<StderrStream, ios_base>(os, -3));
        let d = bit_cast::<f64, _>(&raw const value);
        ostream::shl_f64(print___iom_t5(os as *mut ostream, setprecision_2(20)), d);
        if isnan_f64(d) {
            print_str(
                ostream::shl_2(
                    ostream::shl_usize(
                        ostream::shl_2(print_str(os as *mut ostream, c" (0x".as_ptr()), Some(hex)),
                        value,
                    ),
                    Some(dec),
                ),
                c")".as_ptr(),
            );
        }
        ostream::shl(os as *mut ostream, Some(endl));
        ios_base::precision_with_prec(rt::virtual_base::<StderrStream, ios_base>(os, -3), precision);
    } else {
        rt::object!(os = StdoutStream::construct());
        let precision = ios_base::precision(rt::virtual_base_const::<StdoutStream, ios_base>(os, -3));
        let d = bit_cast::<f64, _>(&raw const value);
        ostream::shl_f64(print___iom_t5(os as *mut ostream, setprecision_2(20)), d);
        if isnan_f64(d) {
            print_str(
                ostream::shl_2(
                    ostream::shl_usize(
                        ostream::shl_2(print_str(os as *mut ostream, c" (0x".as_ptr()), Some(hex)),
                        value,
                    ),
                    Some(dec),
                ),
                c")".as_ptr(),
            );
        }
        ostream::shl(os as *mut ostream, Some(endl));
        ios_base::precision_with_prec(rt::virtual_base::<StdoutStream, ios_base>(os, -3), precision);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub const RUNTIME_DEBUG_PRINT_FLOAT_IMPL_NUM16_BIT_CHUNKS: i32 = 4;

pub unsafe fn runtime_print_with_name_for_assert(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_print_with_name_for_assert_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_print_with_name_for_assert_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    let name = cast::<String, Object, _, Tagged<String>>(args.index(0));
    printf(c" * ".as_ptr(), rt::va!());
    rt::object!(stream = StringCharacterStream::construct(name, 0));
    while StringCharacterStream::has_more(stream) {
        let character = StringCharacterStream::get_next(stream);
        printf(c"%c".as_ptr(), rt::va!(character as i32));
    }
    printf(c": ".as_ptr(), rt::va!());
    objects::short_print(args.index(1), *stdout.p());
    printf(c"\n".as_ptr(), rt::va!());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_debug_trace(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_trace_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_trace_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    Isolate::print_stack(isolate, *stdout.p(), PrintStackMode::PrintStackVerbose, AllowAllocation::new(true));
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_debug_trace_minimal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_trace_minimal_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_trace_minimal_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    Isolate::print_minimal_stack(isolate, *stdout.p());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

/// This will not allocate (flatten the string), but it may run
/// very slowly for very deeply nested ConsStrings.  For debugging use only.
pub unsafe fn runtime_global_print(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // This will not allocate (flatten the string), but it may run
    // very slowly for very deeply nested ConsStrings.  For debugging use only.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_global_print_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_global_print_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // This is exposed to tests / fuzzers; handle variable arguments gracefully.
    let mut output_stream = *stdout.p();
    if args.length() >= 2 {
        // Args: object, stream.
        if is_smi_object(args.index(1)) {
            let output_int = cast::<Smi, Object, _, TaggedSmi>(args.index(1)).value();
            if output_int == fileno(*stderr.p()) {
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
    while StringCharacterStream::has_more(stream) {
        let character = StringCharacterStream::get_next(stream);
        printf_io_file(output_stream, c"%c".as_ptr(), rt::va!(character as i32));
    }
    fflush(output_stream);
    TaggedObject::from_tagged_impl(string.base.base)
}

pub unsafe fn runtime_system_break(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_system_break_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_system_break_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // The code below doesn't create handles, but when breaking here in GDB
    // having a handle scope might be useful.
    let _scope = rt::scoped(HandleScope::new(isolate));
    OS::debug_break();
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_set_force_slow_path(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_force_slow_path_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_force_slow_path_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let arg = args.index(0);
    if is_true_object(arg) {
        Isolate::set_force_slow_path(isolate, true);
    } else {
        // This function is fuzzer exposed and as such we might not always have an
        // input that is_true or IsFalse. In these cases we assume that if !is_true
        // then it IsFalse when fuzzing.
        // DCHECK(IsFalse(arg) || v8_flags.fuzzing);
        Isolate::set_force_slow_path(isolate, false);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_abort(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_abort_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_abort_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let message_id = args.smi_value_at(0);
    let message = get_abort_reason(AbortReason::from_raw(message_id as u8));
    OS::print_error(c"abort: %s\n".as_ptr(), rt::va!(message));
    Isolate::print_stack(isolate, *stderr.p(), PrintStackMode::PrintStackVerbose, AllowAllocation::new(true));
    OS::abort()
}

pub unsafe fn runtime_abort_js(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_abort_js_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_abort_js_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let message = DirectHandle::from_handle(args.at::<String>(0));
    if V8_FLAGS.disable_abortjs.to_value() {
        OS::print_error(
            c"[disabled] abort: %s\n".as_ptr(),
            rt::va!(rt::scoped(String::to_c_string(message.arrow().arrow().arrow(), ptr::null_mut())).0.get()),
        );
        return TaggedObject::new();
    }
    OS::print_error(
        c"abort: %s\n".as_ptr(),
        rt::va!(rt::scoped(String::to_c_string(message.arrow().arrow().arrow(), ptr::null_mut())).0.get()),
    );
    Isolate::print_stack(isolate, *stderr.p(), PrintStackMode::PrintStackVerbose, AllowAllocation::new(true));
    OS::abort()
}

pub unsafe fn runtime_abort_csa_dcheck(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_abort_csa_dcheck_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_abort_csa_dcheck_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let message = DirectHandle::from_handle(args.at::<String>(0));
    if controlled_crashes_are_harmless() {
        OS::print_error(c"Safely terminating process due to CSA check failure\n".as_ptr(), rt::va!());
        // Also prefix the error message (printed below). This has two purposes:
        // (1) it makes it clear that this error is deemed "safe" (2) it causes
        // fuzzers that pattern-match on stderr output to ignore these failures.
        OS::print_error(
            c"The following harmless failure was encountered: %s\n".as_ptr(),
            rt::va!(rt::scoped(String::to_c_string(message.arrow().arrow().arrow(), ptr::null_mut())).0.get()),
        );
    } else {
        rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, message_str = String::to_c_string(message.arrow().arrow().arrow(), ptr::null_mut()));
        OS::print_error(c"abort: CSA_DCHECK failed: %s\n\n".as_ptr(), rt::va!(message_str.get()));
        Isolate::push_stack_trace_and_die(
            isolate,
            message_str.get(),
            HeapObject::ptr(message.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
        );
    }
    OS::abort()
}

pub unsafe fn runtime_disassemble_function(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_disassemble_function_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_disassemble_function_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_verify_get_js_builtin_state(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_verify_get_js_builtin_state_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_verify_get_js_builtin_state_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn stack_size(isolate: *mut Isolate) -> i32 {
    let mut n: i32 = 0;
    {
        rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
        while !JavaScriptStackFrameIterator::done(it) {
            n = n.wrapping_add(1);
            JavaScriptStackFrameIterator::advance(it);
        }
    }
    n
}

pub unsafe fn print_indentation(stack_size: i32) {
    let max_display: i32 = 80;
    if stack_size <= max_display {
        printf(c"%4d:%*s".as_ptr(), rt::va!(stack_size, stack_size, rt::EMPTY.as_ptr()));
    } else {
        printf(c"%4d:%*s".as_ptr(), rt::va!(stack_size, max_display, c"...".as_ptr()));
    }
}

pub unsafe fn runtime_trace_enter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_trace_enter_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_trace_enter_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    print_indentation(stack_size(isolate));
    JavaScriptFrame::print_top(isolate, *stdout.p(), true, false);
    printf(c" {\n".as_ptr(), rt::va!());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_trace_exit(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_trace_exit_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_trace_exit_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let obj = args.index(0);
    print_indentation(stack_size(isolate));
    printf(c"} -> ".as_ptr(), rt::va!());
    objects::short_print(obj, *stdout.p());
    printf(c"\n".as_ptr(), rt::va!());
    // return TOS
    obj
}

pub unsafe fn runtime_have_same_map(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_have_same_map_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_have_same_map_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(!is_smi_object(args.index(0)), c"!IsSmi(args[0])");
    check_unless_fuzzing!(!is_smi_object(args.index(1)), c"!IsSmi(args[1])");
    let obj1 = cast::<HeapObject, Object, _, TaggedHeapObject>(args.index(0));
    let obj2 = cast::<HeapObject, Object, _, TaggedHeapObject>(args.index(1));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(
            Isolate::heap_mut(isolate),
            HeapObject::map(obj1.arrow()).base.base.eq(HeapObject::map(obj2.arrow()).base.base),
        )
        .base
        .base,
    )
}

pub unsafe fn runtime_in_large_object_space(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_in_large_object_space_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_in_large_object_space_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_heap_object(args.index(0)), c"IsHeapObject(args[0])");
    let obj = cast::<HeapObject, Object, _, TaggedHeapObject>(args.index(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(
            Isolate::heap_mut(isolate),
            (!Heap::new_lo_space(Isolate::heap_mut(isolate)).is_null()
                && LargeObjectSpace::contains(
                    Heap::new_lo_space(Isolate::heap_mut(isolate)) as *const LargeObjectSpace,
                    obj,
                ))
                || LargeObjectSpace::contains(
                    Heap::code_lo_space(Isolate::heap_mut(isolate)) as *const LargeObjectSpace,
                    obj,
                )
                || LargeObjectSpace::contains(
                    Heap::lo_space(Isolate::heap_mut(isolate)) as *const LargeObjectSpace,
                    obj,
                ),
        )
        .base
        .base,
    )
}

pub unsafe fn runtime_has_elements_in_a_large_object_space(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_elements_in_a_large_object_space_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_elements_in_a_large_object_space_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_array(args.index(0)), c"IsJSArray(args[0])");
    let array = cast::<JSArray, Object, _, Tagged<JSArray>>(args.index(0));
    let elements = JSObject::elements(array.arrow() as *const JSObject);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(
            Isolate::heap_mut(isolate),
            (!Heap::new_lo_space(Isolate::heap_mut(isolate)).is_null()
                && LargeObjectSpace::contains(
                    Heap::new_lo_space(Isolate::heap_mut(isolate)) as *const LargeObjectSpace,
                    elements.base,
                ))
                || LargeObjectSpace::contains(
                    Heap::lo_space(Isolate::heap_mut(isolate)) as *const LargeObjectSpace,
                    elements.base,
                ),
        )
        .base
        .base,
    )
}

pub unsafe fn runtime_has_cow_elements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_cow_elements_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_cow_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_array(args.index(0)), c"IsJSArray(args[0])");
    let array = cast::<JSArray, Object, _, Tagged<JSArray>>(args.index(0));
    let elements = JSObject::elements(array.arrow() as *const JSObject);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), FixedArrayBase::is_cow_array(elements.arrow())).base.base,
    )
}

pub unsafe fn runtime_in_young_generation(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_in_young_generation_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_in_young_generation_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let obj = args.index(0);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), HeapLayout::in_young_generation(obj)).base.base,
    )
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_disallow_codegen_from_strings_impl(args, isolate).base.ptr()
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn runtime_disallow_codegen_from_strings_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_boolean(args.index(0)), c"IsBoolean(args[0])");
    let flag = Boolean::to_bool(cast::<Boolean, Object, _, Tagged<Boolean>>(args.index(0)).arrow(), isolate);
    let v8_isolate = isolate as *mut v8_isolate::Isolate;
    v8_isolate::Isolate::set_modify_code_generation_from_strings_callback(
        v8_isolate,
        if flag { Some(disallow_codegen_from_strings_callback_plain) } else { None },
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_regexp_has_bytecode(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_has_bytecode_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_has_bytecode_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(is_js_regexp(args.index(0)), c"IsJSRegExp(args[0])");
    check_unless_fuzzing!(is_boolean(args.index(1)), c"IsBoolean(args[1])");
    let regexp = args.at::<JSRegExp>(0);
    let is_latin1 = Boolean::to_bool(args.at::<Boolean>(1).arrow().arrow(), isolate);
    let mut result = false;
    if JSRegExp::has_data(regexp.arrow().arrow()) {
        let data = JSRegExp::data(regexp.arrow().arrow(), IsolateForSandbox::new(isolate));
        if matches!(RegExpData::type_tag(data.arrow()), RegExpDataType::IRREGEXP) {
            result = IrRegExpData::has_bytecode(
                trusted_cast::<IrRegExpData, RegExpData, _, Tagged<IrRegExpData>>(data).arrow(),
                is_latin1,
            );
        }
    }
    TaggedObject::from_tagged_impl(Heap::to_boolean(Isolate::heap_mut(isolate), result).base.base)
}

pub unsafe fn runtime_regexp_has_native_code(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_has_native_code_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_has_native_code_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(is_js_regexp(args.index(0)), c"IsJSRegExp(args[0])");
    check_unless_fuzzing!(is_boolean(args.index(1)), c"IsBoolean(args[1])");
    let regexp = args.at::<JSRegExp>(0);
    let is_latin1 = Boolean::to_bool(args.at::<Boolean>(1).arrow().arrow(), isolate);
    let mut result = false;
    if JSRegExp::has_data(regexp.arrow().arrow()) {
        let data = JSRegExp::data(regexp.arrow().arrow(), IsolateForSandbox::new(isolate));
        if matches!(RegExpData::type_tag(data.arrow()), RegExpDataType::IRREGEXP) {
            result = IrRegExpData::has_code(
                trusted_cast::<IrRegExpData, RegExpData, _, Tagged<IrRegExpData>>(data).arrow(),
                is_latin1,
            );
        }
    }
    TaggedObject::from_tagged_impl(Heap::to_boolean(Isolate::heap_mut(isolate), result).base.base)
}

/// Returns true iff the regexp cannot match a string starting with |c|,
/// according to the quick-check filters.  Lets tests assert that a filter was
/// actually built, which exec results alone cannot show.
pub unsafe fn runtime_regexp_quick_check_rejects(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Returns true iff the regexp cannot match a string starting with |c|,
    // according to the quick-check filters.  Lets tests assert that a filter was
    // actually built, which exec results alone cannot show.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_quick_check_rejects_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_quick_check_rejects_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(is_js_regexp(args.index(0)), c"IsJSRegExp(args[0])");
    check_unless_fuzzing!(is_string(args.index(1)), c"IsString(args[1])");
    let regexp = args.at::<JSRegExp>(0);
    let string = args.at::<String>(1);
    check_unless_fuzzing!(String::length(string.arrow().arrow()) == 1, c"string->length() == 1");
    if !JSRegExp::has_data(regexp.arrow().arrow()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    let no_gc = DisallowGarbageCollection::new();
    let mut content = rt::room!(FlatContent);
    String::get_flat_content(&raw mut content, string.arrow().arrow(), &raw const no_gc);
    if !FlatContent::is_one_byte(&raw const content) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(
            Isolate::heap_mut(isolate),
            RegExpData::quick_check_rejects(
                JSRegExp::data(regexp.arrow().arrow(), IsolateForSandbox::new(isolate)).arrow(),
                FlatContent::to_one_byte_vector(&raw const content),
                0,
            ),
        )
        .base
        .base,
    )
}

pub unsafe fn runtime_regexp_type_tag(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_type_tag_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_type_tag_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _shs = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_regexp(args.index(0)), c"IsJSRegExp(args[0])");
    let regexp = cast::<JSRegExp, Object, _, Tagged<JSRegExp>>(args.index(0));
    let type_str: *const i8 = if JSRegExp::has_data(regexp.arrow()) {
        match RegExpData::type_tag(JSRegExp::data(regexp.arrow(), IsolateForSandbox::new(isolate)).arrow()) {
            RegExpDataType::ATOM => c"ATOM".as_ptr(),
            RegExpDataType::IRREGEXP => c"IRREGEXP".as_ptr(),
            RegExpDataType::EXPERIMENTAL => c"EXPERIMENTAL".as_ptr(),
        }
    } else {
        c"NOT_COMPILED".as_ptr()
    };
    TaggedObject::from_tagged_impl(
        FactoryBase::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            type_str,
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_regexp_is_unmodified(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_is_unmodified_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_is_unmodified_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _shs = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_regexp(args.index(0)), c"IsJSRegExp(args[0])");
    let regexp = DirectHandle::from_handle(args.at::<JSRegExp>(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), RegExp::is_unmodified_regexp(isolate, regexp)).base.base,
    )
}

pub unsafe fn runtime_has_fast_elements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fast_elements_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_fast_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = args.at::<JSObject>(0);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_fast_elements(obj.arrow().arrow())).base.base,
    )
}

pub unsafe fn runtime_has_smi_elements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_smi_elements_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_smi_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = args.at::<JSObject>(0);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_smi_elements(obj.arrow().arrow())).base.base,
    )
}

pub unsafe fn runtime_has_object_elements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_object_elements_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_object_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = args.at::<JSObject>(0);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_object_elements(obj.arrow().arrow())).base.base,
    )
}

pub unsafe fn runtime_has_smi_or_object_elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_smi_or_object_elements_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_smi_or_object_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = args.at::<JSObject>(0);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_smi_or_object_elements(obj.arrow().arrow()))
            .base
            .base,
    )
}

pub unsafe fn runtime_has_double_elements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_double_elements_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_double_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = args.at::<JSObject>(0);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_double_elements(obj.arrow().arrow())).base.base,
    )
}

pub unsafe fn runtime_has_holey_elements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_holey_elements_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_holey_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = args.at::<JSObject>(0);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_holey_elements(obj.arrow().arrow())).base.base,
    )
}

pub unsafe fn runtime_has_dictionary_elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_dictionary_elements_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_dictionary_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = args.at::<JSObject>(0);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_dictionary_elements(obj.arrow().arrow())).base.base,
    )
}

pub unsafe fn runtime_has_packed_elements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_packed_elements_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_packed_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = args.at::<JSObject>(0);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_packed_elements(obj.arrow().arrow())).base.base,
    )
}

pub unsafe fn runtime_has_sloppy_arguments_elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_sloppy_arguments_elements_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_sloppy_arguments_elements_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = args.at::<JSObject>(0);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_sloppy_arguments_elements(obj.arrow().arrow()))
            .base
            .base,
    )
}

/// Properties test sitting with elements tests - not fooling anyone.
pub unsafe fn runtime_has_fast_properties(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Properties test sitting with elements tests - not fooling anyone.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fast_properties_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_fast_properties_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // Properties test sitting with elements tests - not fooling anyone.
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = args.at::<JSObject>(0);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(
            Isolate::heap_mut(isolate),
            JSReceiver::has_fast_properties(obj.arrow().arrow() as *const JSReceiver),
        )
        .base
        .base,
    )
}

pub unsafe fn runtime_has_fixed_bigint64_elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_bigint64_elements_impl(args, isolate).base.ptr()
}

pub unsafe fn runtime_has_fixed_big_uint64_elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_big_uint64_elements_impl(args, isolate).base.ptr()
}

pub unsafe fn runtime_has_fixed_float16_elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_float16_elements_impl(args, isolate).base.ptr()
}

pub unsafe fn runtime_has_fixed_float32_elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_float32_elements_impl(args, isolate).base.ptr()
}

pub unsafe fn runtime_has_fixed_float64_elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_float64_elements_impl(args, isolate).base.ptr()
}

pub unsafe fn runtime_has_fixed_int16_elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_int16_elements_impl(args, isolate).base.ptr()
}

pub unsafe fn runtime_has_fixed_int32_elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_int32_elements_impl(args, isolate).base.ptr()
}

pub unsafe fn runtime_has_fixed_int8_elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_int8_elements_impl(args, isolate).base.ptr()
}

pub unsafe fn runtime_has_fixed_uint16_elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_uint16_elements_impl(args, isolate).base.ptr()
}

pub unsafe fn runtime_has_fixed_uint32_elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_uint32_elements_impl(args, isolate).base.ptr()
}

pub unsafe fn runtime_has_fixed_uint8_clamped_elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_uint8_clamped_elements_impl(args, isolate).base.ptr()
}

pub unsafe fn runtime_has_fixed_uint8_elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fixed_uint8_elements_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_bigint64_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_fixed_bigint64_elements(obj.arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_big_uint64_elements_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_fixed_big_uint64_elements(obj.arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_float16_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_fixed_float16_elements(obj.arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_float32_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_fixed_float32_elements(obj.arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_float64_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_fixed_float64_elements(obj.arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_int16_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_fixed_int16_elements(obj.arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_int32_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_fixed_int32_elements(obj.arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_int8_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_fixed_int8_elements(obj.arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_uint16_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_fixed_uint16_elements(obj.arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_uint32_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_fixed_uint32_elements(obj.arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_uint8_clamped_elements_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_fixed_uint8_clamped_elements(obj.arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn runtime_has_fixed_uint8_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 1 {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !is_js_object(args.index(0)) {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = cast::<JSObject, Object, _, Tagged<JSObject>>(args.index(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), JSObject::has_fixed_uint8_elements(obj.arrow())).base.base,
    )
}

pub unsafe fn runtime_is_concat_spreadable_protector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_concat_spreadable_protector_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_concat_spreadable_protector_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), Protectors::is_is_concat_spreadable_lookup_chain_intact(isolate))
            .base
            .base,
    )
}

pub unsafe fn runtime_typed_array_species_protector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_typed_array_species_protector_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_typed_array_species_protector_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), Protectors::is_typed_array_species_lookup_chain_intact(isolate))
            .base
            .base,
    )
}

pub unsafe fn runtime_regexp_species_protector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_species_protector_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_species_protector_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), Protectors::is_regexp_species_lookup_chain_intact(isolate))
            .base
            .base,
    )
}

pub unsafe fn runtime_promise_species_protector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_promise_species_protector_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_promise_species_protector_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), Protectors::is_promise_species_lookup_chain_intact(isolate))
            .base
            .base,
    )
}

pub unsafe fn runtime_array_species_protector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_array_species_protector_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_array_species_protector_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), Protectors::is_array_species_lookup_chain_intact(isolate))
            .base
            .base,
    )
}

pub unsafe fn runtime_map_iterator_protector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_map_iterator_protector_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_map_iterator_protector_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), Protectors::is_map_iterator_lookup_chain_intact(isolate))
            .base
            .base,
    )
}

pub unsafe fn runtime_set_iterator_protector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_iterator_protector_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_iterator_protector_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), Protectors::is_set_iterator_lookup_chain_intact(isolate))
            .base
            .base,
    )
}

pub unsafe fn runtime_string_iterator_protector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_iterator_protector_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_iterator_protector_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), Protectors::is_string_iterator_lookup_chain_intact(isolate))
            .base
            .base,
    )
}

pub unsafe fn runtime_array_iterator_protector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_array_iterator_protector_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_array_iterator_protector_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), Protectors::is_array_iterator_lookup_chain_intact(isolate))
            .base
            .base,
    )
}

pub unsafe fn runtime_no_elements_protector(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_no_elements_protector_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_no_elements_protector_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), Protectors::is_no_elements_intact(isolate)).base.base,
    )
}

pub unsafe fn runtime_string_wrapper_to_primitive_protector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_wrapper_to_primitive_protector_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_wrapper_to_primitive_protector_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), Protectors::is_string_wrapper_to_primitive_intact(isolate))
            .base
            .base,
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // For use by tests and fuzzers. It
    //
    // 1. serializes a snapshot of the current isolate,
    // 2. deserializes the snapshot,
    // 3. and runs VerifyHeap on the resulting isolate.
    //
    // The current isolate should not be modified by this call and can keep running
    // once it completes.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_serialize_deserialize_now_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_serialize_deserialize_now_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // TODO(353971258): This function is not currently exposed to fuzzers.
    // Investigate if it should be.
    let _scope = rt::scoped(HandleScope::new(isolate));
    Snapshot::serialize_deserialize_and_verify_for_testing(
        isolate,
        DirectHandle::<contexts::Context>::from_handle_native_context(Isolate::native_context(isolate)),
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_heap_object_verify(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_heap_object_verify_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_heap_object_verify_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _shs = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let object = DirectHandle::from_handle(args.at::<Object>(0));
    check!(is_object(object.deref_object().base), c"IsObject(*object)");
    if is_heap_object(object.deref_object()) {
        check!(
            is_map_heap_object(
                HeapObject::map(cast::<HeapObject, Object, _, TaggedHeapObject>(object.deref_object()).arrow()).base
            ),
            c"IsMap(Cast<HeapObject>(*object)->map())"
        );
    } else {
        check!(is_smi_object(object.deref_object()), c"IsSmi(*object)");
    }
    TaggedObject::from_tagged_impl(Heap::to_boolean(Isolate::heap_mut(isolate), true).base.base)
}

pub unsafe fn runtime_complete_inobject_slack_tracking(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_complete_inobject_slack_tracking_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_complete_inobject_slack_tracking_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // TODO(353928347): This function is not currently exposed to fuzzers.
    // Investigate if it should be.
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_object(args.index(0)), c"IsJSObject(args[0])");
    let object = DirectHandle::from_handle(args.at::<JSObject>(0));
    MapUpdater::complete_inobject_slack_tracking(
        isolate,
        HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
    );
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Called from the %MajorGCForCompilerTesting intrinsic, this function triggers
    // a full (major) GC. Maglev and Turbofan/Turboshaft will recognize that it
    // doesn't have any side effects beyond triggering a GC, and it thus shouldn't
    // interfere too much with most optimizations (except a few like allocation
    // folding). If you need finer control over the GC, use the `gc()` function in
    // combination for --expose-gc, but optimizing compilers will treat that as a
    // generic runtime call with arbitrary side effects, which may impact various
    // optimizations.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_major_gc_for_compiler_testing_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_major_gc_for_compiler_testing_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(
        V8_FLAGS.allow_natives_syntax.to_value() || V8_FLAGS.allow_natives_for_differential_fuzzing.to_value(),
        c"v8_flags.allow_natives_syntax || v8_flags.allow_natives_for_differential_fuzzing"
    );
    check_unless_fuzzing!(args.length() == 0, c"args.length() == 0");
    Heap::collect_garbage(
        Isolate::heap_mut(isolate),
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_turbofan_static_assert_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_turbofan_static_assert_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // Always lowered to StaticAssert node in Turbofan, so we never get here in
    // compiled code.
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_assert_peeled(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_assert_peeled_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_assert_peeled_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // In Turbolev this is lowered to an AssertPeeled node that the loop peeler
    // removes when it peels the surrounding loop, so we never reach this in
    // compiled code once peeling fires.
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_assert_not_peeled(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_assert_not_peeled_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_assert_not_peeled_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // In Turbolev this is lowered to an AssertPeeled node that fails compilation
    // if the loop peeler peels the surrounding loop, so we never reach this in
    // compiled code unless the loop was (correctly) left unpeeled.
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_assert_escape_analysis_elided(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_assert_escape_analysis_elided_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_assert_escape_analysis_elided_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // Always removed during escape analysis in Turbolev, so we never get here in
    // compiled code (if it was elided). If it wasn't elided, we crash during
    // compile. In interpreter, we just return undefined.
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_is_being_interpreted(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_being_interpreted_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_being_interpreted_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // Always lowered to false in Turbofan, so we never get here in compiled code.
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base)
}

pub unsafe fn runtime_enable_code_logging_for_testing(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_enable_code_logging_for_testing_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_enable_code_logging_for_testing_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // The {NoopListener} currently does nothing on any callback, but reports
    // {true} on {is_listening_to_code_events()}. Feel free to add assertions to
    // any method to further test the code logging callbacks.
    if NOOP_LISTENER_GUARD.begin() {
        LeakyObject::<NoopListener>::construct_3(NOOP_LISTENER.p());
        NOOP_LISTENER_GUARD.end();
    }
    WasmEngine::enable_code_logging(get_wasm_engine(), isolate);
    Logger::add_listener(
        Isolate::logger(isolate),
        LeakyObject::<NoopListener>::get(NOOP_LISTENER.p()) as *mut LogEventListener,
    );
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

impl NoopListener {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: LogEventListener::new() };
        this.base.vptr = rt::table!(NOOP_LISTENER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LogEventListener::destroy(this as *mut LogEventListener); }

    #[inline]
    pub unsafe fn code_create_event(this: *mut Self, tag: CodeTag, code: DirectHandle<AbstractCode>, name: *const i8) {}

    #[inline]
    pub unsafe fn code_create_event_name(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<Name>,
    ) {
    }

    #[inline]
    pub unsafe fn code_create_event_shared_function_info(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<Name>,
    ) {
    }

    #[inline]
    pub unsafe fn code_create_event_shared_function_info_with_line(
        this: *mut Self,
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
        this: *mut Self,
        tag: CodeTag,
        code: *const WasmCode,
        name: ConstVector<i8>,
        source_url: string_view,
        code_offset: i32,
        script_id: i32,
    ) {
    }

    #[inline]
    pub unsafe fn callback_event(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn getter_callback_event(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn setter_callback_event(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {}

    #[inline]
    pub unsafe fn regexp_code_create_event(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
    ) {
    }

    #[inline]
    pub unsafe fn code_move_event(this: *mut Self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {}

    #[inline]
    pub unsafe fn bytecode_move_event(this: *mut Self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {}

    #[inline]
    pub unsafe fn shared_function_info_move_event(this: *mut Self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn native_context_move_event(this: *mut Self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn code_moving_gc_event(this: *mut Self) {}

    #[inline]
    pub unsafe fn code_disable_opt_event(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }

    #[inline]
    pub unsafe fn code_deopt_event(
        this: *mut Self,
        code: DirectHandle<Code>,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
    }

    #[inline]
    pub unsafe fn code_dependency_change_event(
        this: *mut Self,
        code: Tagged<Code>,
        shared: Tagged<SharedFunctionInfo>,
        reason: *const i8,
    ) {
    }

    #[inline]
    pub unsafe fn weak_code_clear_event(this: *mut Self) {}

    #[inline]
    pub unsafe fn is_listening_to_code_events(this: *mut Self) -> bool { true }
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
    pub code_create_event_5: unsafe fn(*mut NoopListener, u8, *const WasmCode, ConstVector<i8>, string_view, i32, i32),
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
        destroy: NoopListener::destroy,
        delete: |p0| unsafe {
            NoopListener::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        code_create_event: |p0, p1, p2, p3| unsafe {
            NoopListener::code_create_event(p0, CodeTag::from_raw(p1), rt::same_bytes(p2), p3)
        },
        code_create_event_2: |p0, p1, p2, p3| unsafe {
            NoopListener::code_create_event_name(p0, CodeTag::from_raw(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
            NoopListener::code_create_event_shared_function_info(
                p0,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            NoopListener::code_create_event_shared_function_info_with_line(
                p0,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            NoopListener::code_create_event_wasm_code(p0, CodeTag::from_raw(p1), p2, p3, p4, p5, p6)
        },
        callback_event: |p0, p1, p2| unsafe { NoopListener::callback_event(p0, rt::same_bytes(p1), p2) },
        getter_callback_event: |p0, p1, p2| unsafe { NoopListener::getter_callback_event(p0, rt::same_bytes(p1), p2) },
        setter_callback_event: |p0, p1, p2| unsafe { NoopListener::setter_callback_event(p0, rt::same_bytes(p1), p2) },
        regexp_code_create_event: |p0, p1, p2, p3| unsafe {
            NoopListener::regexp_code_create_event(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        code_move_event: |p0, p1, p2| unsafe {
            NoopListener::code_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        bytecode_move_event: |p0, p1, p2| unsafe {
            NoopListener::bytecode_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        shared_function_info_move_event: NoopListener::shared_function_info_move_event,
        native_context_move_event: NoopListener::native_context_move_event,
        code_moving_gc_event: NoopListener::code_moving_gc_event,
        code_disable_opt_event: |p0, p1, p2| unsafe {
            NoopListener::code_disable_opt_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
            NoopListener::code_deopt_event(p0, rt::same_bytes(p1), DeoptimizeKind::from_raw(p2), p3, p4)
        },
        code_dependency_change_event: |p0, p1, p2, p3| unsafe {
            NoopListener::code_dependency_change_event(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
        },
        weak_code_clear_event: NoopListener::weak_code_clear_event,
        is_listening_to_code_events: NoopListener::is_listening_to_code_events,
        allows_code_compaction: |p0| unsafe { LogEventListener::allows_code_compaction(p0 as *mut LogEventListener) },
    },
},));

pub static NOOP_LISTENER: rt::Global<LeakyObject<NoopListener>> = rt::Global::zeroed();

pub static NOOP_LISTENER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

rt::forward!(NoopListener as New: new() -> Self = Self::new);

pub unsafe fn runtime_new_regexp_with_backtrack_limit(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_new_regexp_with_backtrack_limit_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_new_regexp_with_backtrack_limit_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 3, c"args.length() == 3");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    check_unless_fuzzing!(is_string(args.index(1)), c"IsString(args[1])");
    check_unless_fuzzing!(is_smi_object(args.index(2)), c"IsSmi(args[2])");
    let pattern = DirectHandle::from_handle(args.at::<String>(0));
    let flags_string = DirectHandle::from_handle(args.at::<String>(1));
    let backtrack_limit = args.smi_value_at(2);
    check_unless_fuzzing!(backtrack_limit >= 0, c"backtrack_limit >= 0");
    let mut maybe_flags = JSRegExp::flags_from_string(isolate, flags_string);
    check_unless_fuzzing!(maybe_flags.base.base.base.base.base.has_value(), c"maybe_flags.has_value()");
    let flags = *optional::value_mut(&raw mut maybe_flags);
    return_result_or_failure!(isolate, JSRegExp::make(isolate, pattern, flags, backtrack_limit as u32), JSRegExp);
}

pub unsafe fn runtime_is64_bit(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is64_bit_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is64_bit_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(Heap::to_boolean(Isolate::heap_mut(isolate), SYSTEM_POINTER_SIZE == 8).base.base)
}

pub unsafe fn runtime_bigint_max_bits(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bigint_max_bits_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_max_bits_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    FactoryBase::<Factory>::new_number_young(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        BigIntBase::MAX_BITS as f64,
    )
    .deref_2()
    .base
}

pub unsafe fn runtime_is_same_heap_object(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_same_heap_object_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_same_heap_object_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(is_heap_object(args.index(0)), c"IsHeapObject(args[0])");
    check_unless_fuzzing!(is_heap_object(args.index(1)), c"IsHeapObject(args[1])");
    let obj1 = DirectHandle::from_handle(args.at::<HeapObject>(0));
    let obj2 = DirectHandle::from_handle(args.at::<HeapObject>(1));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(
            Isolate::heap_mut(isolate),
            HeapObject::address(obj1.arrow().arrow_heap_object().arrow())
                == HeapObject::address(obj2.arrow().arrow_heap_object().arrow()),
        )
        .base
        .base,
    )
}

pub unsafe fn runtime_is_shared_string(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_shared_string_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_shared_string_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_heap_object(args.index(0)), c"IsHeapObject(args[0])");
    let obj = DirectHandle::from_handle(args.at::<HeapObject>(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(
            Isolate::heap_mut(isolate),
            is_string_heap_object(obj.deref_heap_object())
                && String::is_shared(cast::<String, HeapObject, _, DirectHandle<String>>(obj).arrow().arrow().arrow()),
        )
        .base
        .base,
    )
}

pub unsafe fn runtime_is_in_writable_shared_space(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_in_writable_shared_space_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_in_writable_shared_space_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    if !is_heap_object(args.index(0)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    let obj = DirectHandle::from_handle(args.at::<HeapObject>(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), HeapLayout::in_writable_shared_space(obj.deref_heap_object()))
            .base
            .base,
    )
}

pub unsafe fn runtime_share_object(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_share_object_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_share_object_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    if !V8_FLAGS.shared_heap.to_value() {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"v8_flags.shared_heap".as_ptr()));
        }
    }
    // String sharing needs to be enabled explicitly. For simplicity, this runtime
    // function only shares any object if shared strings are enabled.
    if !V8_FLAGS.shared_strings.to_value() {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"v8_flags.shared_strings".as_ptr()));
        }
    }
    if is_smi_object(args.index(0)) {
        return args.index(0);
    }
    check_unless_fuzzing!(is_heap_object(args.index(0)), c"IsHeapObject(args[0])");
    let obj = args.at::<HeapObject>(0);
    let should_throw: ShouldThrow =
        if V8_FLAGS.fuzzing.to_value() { ShouldThrow::DontThrow } else { ShouldThrow::ThrowOnError };
    let maybe_shared = MaybeDirectHandle::from_maybe_handle(Object::share_heap_object(isolate, obj, should_throw));
    let mut shared = DirectHandle::<Object>::new();
    check_unless_fuzzing!(maybe_shared.to_handle(&raw mut shared), c"maybe_shared.ToHandle(&shared)");
    shared.deref_object()
}

pub unsafe fn runtime_is_in_place_internalizable_string(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_in_place_internalizable_string_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_in_place_internalizable_string_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_heap_object(args.index(0)), c"IsHeapObject(args[0])");
    let obj = DirectHandle::from_handle(args.at::<HeapObject>(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(
            Isolate::heap_mut(isolate),
            is_string_heap_object(obj.deref_heap_object())
                && String::is_in_place_internalizable(cast::<String, HeapObject, _, _>(obj.deref_heap_object())),
        )
        .base
        .base,
    )
}

pub unsafe fn runtime_is_internalized_string(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_internalized_string_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_internalized_string_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_heap_object(args.index(0)), c"IsHeapObject(args[0])");
    let obj = DirectHandle::from_handle(args.at::<HeapObject>(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap_mut(isolate), is_internalized_string_heap_object(obj.deref_heap_object()))
            .base
            .base,
    )
}

pub unsafe fn runtime_string_to_c_string(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_to_c_string_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_to_c_string_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    let string = DirectHandle::from_handle(args.at::<String>(0));
    let mut output_length: usize = 0;
    rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, bytes = String::to_c_string(string.arrow().arrow().arrow(), &raw mut output_length));
    let result = DirectHandle::from_handle(
        Factory::new_js_array_buffer_and_backing_store(
            Isolate::factory(isolate),
            output_length,
            InitializedFlag::new(false),
            AllocationType::Young,
        )
        .to_handle_checked(),
    );
    rt::memcpy(
        JSArrayBuffer::backing_store(result.arrow().arrow().arrow()),
        bytes.get() as *const rt::c_void,
        output_length,
    );
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub unsafe fn runtime_string_utf8_value(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_utf8_value_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_utf8_value_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    let string = DirectHandle::from_handle(args.at::<String>(0));
    let v8_isolate = isolate as *mut v8_isolate::Isolate;
    rt::object!(value = Utf8Value::construct(v8_isolate, Local::<Value>::from_local(Utils::to_local_string(string))));
    let result = DirectHandle::from_handle(
        Factory::new_js_array_buffer_and_backing_store(
            Isolate::factory(isolate),
            Utf8Value::length(value),
            InitializedFlag::new(false),
            AllocationType::Young,
        )
        .to_handle_checked(),
    );
    rt::memcpy(
        JSArrayBuffer::backing_store(result.arrow().arrow().arrow()),
        Utf8Value::deref_mut(value) as *const rt::c_void,
        Utf8Value::length(value),
    );
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub unsafe fn runtime_shared_gc(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_shared_gc_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_shared_gc_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    check_unless_fuzzing!(Isolate::has_shared_space(isolate), c"isolate->has_shared_space()");
    Heap::collect_garbage_shared(
        Isolate::heap_mut(isolate),
        Isolate::main_thread_local_heap(isolate),
        GarbageCollectionReason::Testing,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_get_weak_collection_size(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_weak_collection_size_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_weak_collection_size_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_weak_collection(args.index(0)), c"IsJSWeakCollection(args[0])");
    let collection = DirectHandle::from_handle(args.at::<JSWeakCollection>(0));
    TaggedObject::from_tagged_impl(
        Smi::from_int(HashTableBase::number_of_elements(
            cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(JSWeakCollection::table(
                collection.arrow().arrow().arrow(),
            ))
            .arrow() as *const HashTableBase,
        ) as i32)
        .base,
    )
}

pub unsafe fn runtime_set_priority_best_effort(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_priority_best_effort_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_priority_best_effort_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    Isolate::set_priority(isolate, IsolatePriority::BestEffort);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_set_priority_user_visible(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_priority_user_visible_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_priority_user_visible_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    Isolate::set_priority(isolate, IsolatePriority::UserVisible);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_set_priority_user_blocking(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_priority_user_blocking_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_priority_user_blocking_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    Isolate::set_priority(isolate, IsolatePriority::UserBlocking);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_is_efficiency_mode_enabled(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_efficiency_mode_enabled_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_efficiency_mode_enabled_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if Isolate::efficiency_mode_enabled(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base)
}

pub unsafe fn runtime_is_undefined_double_enabled(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_undefined_double_enabled_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_undefined_double_enabled_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base)
}

pub unsafe fn runtime_set_battery_saver_mode(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_battery_saver_mode_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_battery_saver_mode_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    if args.at::<Object>(0).deref_object().base.eq(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base) {
        Isolate::set_battery_saver_mode_enabled(isolate, true);
    } else {
        Isolate::set_battery_saver_mode_enabled(isolate, false);
    }
    // If the override flag is set changing the mode has no effect.
    if V8_FLAGS.battery_saver_mode.value().base.base.base.base.base.has_value() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base)
}

/// Returns true if the tiering state (liftoff, turbofan) of wasm functions can
/// be asserted in a predictable way.
pub unsafe fn runtime_is_wasm_tiering_predictable(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Returns true if the tiering state (liftoff, turbofan) of wasm functions can
    // be asserted in a predictable way.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_wasm_tiering_predictable_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_wasm_tiering_predictable_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // DCHECK_EQ(args.length(), 0);
    let single_isolate = *G_NUM_ISOLATES_FOR_TESTING.p() == 1;
    let stress_deopt = V8_FLAGS.deopt_every_n_times.to_value() > 0;
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(single_isolate && !stress_deopt).base.base.base,
    )
}

pub unsafe fn runtime_get_feedback(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_feedback_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_feedback_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let function_object = DirectHandle::from_handle(args.at::<Object>(0));
    check_unless_fuzzing!(is_js_function(function_object.deref_object()), c"IsJSFunction(*function_object)");
    let function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(function_object);
    let has_feedback_vector = JSFunction::has_feedback_vector(function.arrow().arrow().arrow());
    let has_bytecode_array =
        SharedFunctionInfo::has_bytecode_array(JSFunction::shared(function.arrow().arrow().arrow()).arrow());
    check_unless_fuzzing!(has_feedback_vector || has_bytecode_array, c"has_feedback_vector || has_bytecode_array");
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_array_buffer_detach_force_wasm(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_array_buffer_detach_force_wasm_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_array_buffer_detach_force_wasm_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // This isn't exposed to fuzzers so doesn't need to handle invalid arguments.
    // DCHECK_LE(args.length(), 2);
    // DCHECK(is_js_array_buffer(*args.at(0)));
    let array_buffer = cast::<JSArrayBuffer, Object, _, Handle<JSArrayBuffer>>(args.at::<Object>(0));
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
    args: *const RuntimeArguments,
    isolate: *mut Isolate,
    arg1: *mut u32,
    arg2: *mut u32,
) -> bool {
    if (*args).length() > 2 {
        return false;
    }
    if (*args).length() == 1 {
        let mut smi = TaggedSmi::new();
        if !try_cast::<Smi, Object, _, _, _, _, _, _, _, _, _>((*args).index(0), &raw mut smi) {
            return false;
        }
        *arg1 = Smi::to_int(TaggedObject::from_tagged_impl(smi.base)) as u32;
        *arg2 = Smi::to_int(TaggedObject::from_tagged_impl(smi.base)).wrapping_add(1) as u32;
    } else if (*args).length() == 2 {
        let mut smi = TaggedSmi::new();
        if !try_cast::<Smi, Object, _, _, _, _, _, _, _, _, _>((*args).index(0), &raw mut smi) {
            return false;
        }
        *arg1 = Smi::to_int(TaggedObject::from_tagged_impl(smi.base)) as u32;
        if !try_cast::<Smi, Object, _, _, _, _, _, _, _, _, _>((*args).index(1), &raw mut smi) {
            return false;
        }
        *arg2 = Smi::to_int(TaggedObject::from_tagged_impl(smi.base)) as u32;
    }
    true
}

pub unsafe fn parse_arguments_for_table_printer(
    args: *const RuntimeArguments,
    isolate: *mut Isolate,
    arg1: *mut u16,
    arg2: *mut u16,
) -> bool {
    if (*args).length() > 2 {
        return false;
    }
    if (*args).length() == 1 {
        let mut smi = TaggedSmi::new();
        if !try_cast::<Smi, Object, _, _, _, _, _, _, _, _, _>((*args).index(0), &raw mut smi) {
            return false;
        }
        *arg1 = Smi::to_int(TaggedObject::from_tagged_impl(smi.base)) as u16;
        *arg2 = Smi::to_int(TaggedObject::from_tagged_impl(smi.base)).wrapping_add(1) as u16;
    } else if (*args).length() == 2 {
        let mut smi = TaggedSmi::new();
        if !try_cast::<Smi, Object, _, _, _, _, _, _, _, _, _>((*args).index(0), &raw mut smi) {
            return false;
        }
        *arg1 = Smi::to_int(TaggedObject::from_tagged_impl(smi.base)) as u16;
        if !try_cast::<Smi, Object, _, _, _, _, _, _, _, _, _>((*args).index(1), &raw mut smi) {
            return false;
        }
        *arg2 = Smi::to_int(TaggedObject::from_tagged_impl(smi.base)) as u16;
    }
    true
}

pub unsafe fn print_cpp_heap_pointer_table_impl(
    isolate: *mut Isolate,
    min_handle: u32,
    max_handle: u32,
    entry_filter: impl Fn(CppHeapPointerTag) -> bool + Copy,
) {
    printf(c"CppHeapPointerTable:\n".as_ptr(), rt::va!());
    printf(c"Object printing not enabled.\n".as_ptr(), rt::va!());
}

pub unsafe fn print_external_pointer_table_impl(
    isolate: *mut Isolate,
    min_handle: u32,
    max_handle: u32,
    entry_filter: impl Fn(ExternalPointerTag) -> bool + Copy,
) {
    printf(c"ExternalPointerTable:\n".as_ptr(), rt::va!());
    printf(c"Object printing not enabled.\n".as_ptr(), rt::va!());
}

pub unsafe fn runtime_debug_print_cpp_heap_pointer_table(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_print_cpp_heap_pointer_table_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_print_cpp_heap_pointer_table_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let mut min_handle: u32 = u32::MIN;
    let mut max_handle: u32 = u32::MAX;
    if !parse_arguments_for_table_printer_u32(&raw const args, isolate, &raw mut min_handle, &raw mut max_handle) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    print_cpp_heap_pointer_table_impl(isolate, min_handle, max_handle, |_: CppHeapPointerTag| -> bool { true });
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_debug_print_cpp_heap_pointer_table_filter_tag(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_print_cpp_heap_pointer_table_filter_tag_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_print_cpp_heap_pointer_table_filter_tag_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let min_handle: u32 = u32::MIN;
    let max_handle: u32 = u32::MAX;
    let mut min_tag = cpp_heap_pointer_tag::FIRST_TAG;
    let mut max_tag = cpp_heap_pointer_tag::LAST_TAG;
    if !parse_arguments_for_table_printer(&raw const args, isolate, &raw mut min_tag, &raw mut max_tag) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    print_cpp_heap_pointer_table_impl(isolate, min_handle, max_handle, move |tag: CppHeapPointerTag| {
        tag >= min_tag && tag < max_tag
    });
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_debug_print_external_pointer_table(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_print_external_pointer_table_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_print_external_pointer_table_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let mut min_handle: u32 = u32::MIN;
    let mut max_handle: u32 = u32::MAX;
    if !parse_arguments_for_table_printer_u32(&raw const args, isolate, &raw mut min_handle, &raw mut max_handle) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    print_external_pointer_table_impl(isolate, min_handle, max_handle, |_: ExternalPointerTag| -> bool { true });
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_debug_print_external_pointer_table_filter_tag(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_print_external_pointer_table_filter_tag_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_print_external_pointer_table_filter_tag_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let min_handle: u32 = u32::MIN;
    let max_handle: u32 = u32::MAX;
    let mut min_tag = FIRST_EXTERNAL_POINTER_TAG;
    let mut max_tag = LAST_EXTERNAL_POINTER_TAG;
    if !parse_arguments_for_table_printer(&raw const args, isolate, &raw mut min_tag, &raw mut max_tag) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    print_external_pointer_table_impl(isolate, min_handle, max_handle, move |tag: ExternalPointerTag| {
        tag >= min_tag && tag < max_tag
    });
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_get_hole_nan_upper(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_hole_nan_upper_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_hole_nan_upper_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 0, c"args.length() == 0");
    FactoryBase::<Factory>::new_number_from_uint::<{ AllocationType::Young as u8 }, Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        HOLE_NAN_UPPER32,
    )
    .deref_2()
    .base
}

pub unsafe fn runtime_get_hole_nan_lower(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_hole_nan_lower_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_hole_nan_lower_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 0, c"args.length() == 0");
    FactoryBase::<Factory>::new_number_from_uint::<{ AllocationType::Young as u8 }, Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        HOLE_NAN_LOWER32,
    )
    .deref_2()
    .base
}

pub unsafe fn runtime_get_hole_nan(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_hole_nan_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_hole_nan_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 0, c"args.length() == 0");
    TaggedObject::from_tagged_impl(
        FactoryBase::new_heap_number_from_bits::<{ AllocationType::Young as u8 }, Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            HOLE_NAN_INT64,
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_get_undefined_nan(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_undefined_nan_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_undefined_nan_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 0, c"args.length() == 0");
    TaggedObject::from_tagged_impl(
        FactoryBase::new_heap_number_from_bits::<{ AllocationType::Young as u8 }, Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            UNDEFINED_NAN_INT64,
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_get_bytecode(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_bytecode_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_bytecode_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_js_function(args.index(0)), c"IsJSFunction(args[0])");
    let function = DirectHandle::from_handle(args.at::<JSFunction>(0));
    let shared = DirectHandle::with_object(JSFunction::shared(function.arrow().arrow().arrow()), isolate);
    if !SharedFunctionInfo::has_bytecode_array(shared.arrow().arrow().arrow()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let bytecode_array = DirectHandle::with_object(
        SharedFunctionInfo::get_bytecode_array_isolate(shared.arrow().arrow().arrow(), isolate),
        isolate,
    );
    if V8_FLAGS.print_bytecode.to_value() {
        printf(c"%%GetBytecode:\n".as_ptr(), rt::va!());
        rt::object!(os = StdoutStream::construct());
        BytecodeArray::disassemble(bytecode_array.arrow().arrow().arrow(), os as *mut ostream);
        ostream::shl(os as *mut ostream, Some(flush));
    }
    let length = BytecodeArray::length(bytecode_array.arrow().arrow().arrow());
    let bytecode_buffer = Factory::new_js_array_buffer_and_backing_store(
        Isolate::factory(isolate),
        length as usize,
        InitializedFlag::new(false),
        AllocationType::Young,
    )
    .to_handle_checked();
    rt::memcpy(
        JSArrayBuffer::backing_store(bytecode_buffer.arrow().arrow()),
        BytecodeArray::get_first_bytecode_address(bytecode_array.arrow().arrow().arrow()) as *const rt::c_void,
        length as usize,
    );
    let constant_pool =
        DirectHandle::with_object(BytecodeArray::constant_pool(bytecode_array.arrow().arrow().arrow()), isolate);
    let cp_length = *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
        constant_pool.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
    ));
    let constant_pool_array = Factory::new_js_array(
        Isolate::factory(isolate),
        cp_length as i32,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    );
    for i in 0..cp_length {
        let value = Handle::<Object>::with_object_object(
            TaggedArrayBase::<TrustedFixedArray, Object, TrustedFixedArrayBase>::get(
                constant_pool.arrow().arrow().arrow()
                    as *const TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase>,
                i,
            ),
            isolate,
        );
        if Object::set_element(
            isolate,
            DirectHandle::from_handle_js_array(constant_pool_array),
            i,
            DirectHandle::from_handle(value),
            ShouldThrow::ThrowOnError,
        )
        .is_empty()
        {
            rt::dcheck!(Isolate::has_exception(isolate));
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    let handler_table =
        DirectHandle::with_object(BytecodeArray::handler_table(bytecode_array.arrow().arrow().arrow()), isolate);
    let ht_length = *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
        handler_table.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
    )) as usize;
    let handler_table_buffer = Factory::new_js_array_buffer_and_backing_store(
        Isolate::factory(isolate),
        ht_length,
        InitializedFlag::new(false),
        AllocationType::Young,
    )
    .to_handle_checked();
    rt::memcpy(
        JSArrayBuffer::backing_store(handler_table_buffer.arrow().arrow()),
        PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(handler_table.arrow().arrow().arrow()
            as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>) as *const rt::c_void,
        ht_length,
    );
    let result = Factory::new_js_object(
        Isolate::factory(isolate),
        DirectHandle::from_handle(Isolate::object_function(isolate)),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    JSObject::add_property_str(
        isolate,
        DirectHandle::from_handle(result),
        c"bytecode".as_ptr(),
        DirectHandle::from_handle_js_array_buffer(bytecode_buffer),
        NONE,
    );
    JSObject::add_property_str(
        isolate,
        DirectHandle::from_handle(result),
        c"constant_pool".as_ptr(),
        DirectHandle::from_handle_js_array(constant_pool_array),
        NONE,
    );
    JSObject::add_property_str(
        isolate,
        DirectHandle::from_handle(result),
        c"handler_table".as_ptr(),
        DirectHandle::from_handle_js_array_buffer(handler_table_buffer),
        NONE,
    );
    JSObject::add_property_str(
        isolate,
        DirectHandle::from_handle(result),
        c"frame_size".as_ptr(),
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            BytecodeArray::frame_size(bytecode_array.arrow().arrow().arrow()),
        )),
        NONE,
    );
    JSObject::add_property_str(
        isolate,
        DirectHandle::from_handle(result),
        c"parameter_count".as_ptr(),
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            BytecodeArray::parameter_count(bytecode_array.arrow().arrow().arrow()) as i32,
        )),
        NONE,
    );
    JSObject::add_property_str(
        isolate,
        DirectHandle::from_handle(result),
        c"max_arguments".as_ptr(),
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            BytecodeArray::max_arguments(bytecode_array.arrow().arrow().arrow()) as i32,
        )),
        NONE,
    );
    JSObject::add_property_str(
        isolate,
        DirectHandle::from_handle(result),
        c"incoming_new_target_or_generator_register".as_ptr(),
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            BytecodeArray::incoming_new_target_or_generator_register(bytecode_array.arrow().arrow().arrow()).index(),
        )),
        NONE,
    );
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub unsafe fn runtime_install_bytecode(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_install_bytecode_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_install_bytecode_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(is_js_function(args.index(0)), c"IsJSFunction(args[0])");
    check_unless_fuzzing!(is_js_object(args.index(1)), c"IsJSObject(args[1])");
    let function = DirectHandle::from_handle(args.at::<JSFunction>(0));
    let input = args.at::<JSObject>(1);
    let get_int_property = move |name: *const i8| -> Maybe<i32> {
        let mut val = Handle::<Object>::new();
        assign_return_on_exception_value!(
            &raw mut val,
            JSReceiver::get_property_str(isolate, DirectHandle::from_handle_js_object(input), name),
            nothing_i32()
        );
        let mut result_obj = Handle::<Object>::new();
        if !Object::to_int32_handle(isolate, val).to_object(&raw mut result_obj) {
            rt::dcheck!(Isolate::has_exception(isolate));
            return nothing_i32();
        }
        let mut result: i32 = 0;
        check!(
            Object::to_int32_object(result_obj.deref_object(), &raw mut result),
            c"Object::ToInt32(*result_obj, &result)"
        );
        just_copy(result)
    };
    let mut bytecode_obj = Handle::<Object>::new();
    let isolate_2 = isolate;
    if !JSReceiver::get_property_str(isolate, DirectHandle::from_handle_js_object(input), c"bytecode".as_ptr())
        .to(&raw mut bytecode_obj)
    {
        rt::dcheck!(Isolate::has_exception(isolate_2));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate_2).exception().base.base.base);
    }
    check_unless_fuzzing!(is_js_array_buffer(bytecode_obj.deref_object()), c"IsJSArrayBuffer(*bytecode_obj)");
    let bytecode_buffer = cast::<JSArrayBuffer, Object, _, Handle<JSArrayBuffer>>(bytecode_obj);
    let mut cp_obj = Handle::<Object>::new();
    let isolate_3 = isolate;
    if !JSReceiver::get_property_str(isolate, DirectHandle::from_handle_js_object(input), c"constant_pool".as_ptr())
        .to(&raw mut cp_obj)
    {
        rt::dcheck!(Isolate::has_exception(isolate_3));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate_3).exception().base.base.base);
    }
    check_unless_fuzzing!(is_js_array(cp_obj.deref_object()), c"IsJSArray(*cp_obj)");
    let cp_array = cast::<JSArray, Object, _, Handle<JSArray>>(cp_obj);
    let cp_length = Smi::to_uint(JSArray::length(cp_array.arrow().arrow()).base);
    let constant_pool = DirectHandle::from_handle(FactoryBase::<Factory>::new_trusted_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        cp_length,
        AllocationType::Trusted,
    ));
    for i in 0..cp_length {
        let mut val = Handle::<Object>::new();
        let isolate_4 = isolate;
        if !JSReceiver::get_element(isolate, DirectHandle::from_handle_js_array(cp_array), i).to(&raw mut val) {
            rt::dcheck!(Isolate::has_exception(isolate_4));
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate_4).exception().base.base.base);
        }
        TaggedArrayBase::<TrustedFixedArray, Object, TrustedFixedArrayBase>::set_value(
            constant_pool.arrow().arrow().arrow()
                as *mut TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase>,
            i,
            val.deref_object(),
            DEFAULT_MODE,
        );
    }
    let mut ht_obj = Handle::<Object>::new();
    let isolate_4 = isolate;
    if !JSReceiver::get_property_str(isolate, DirectHandle::from_handle_js_object(input), c"handler_table".as_ptr())
        .to(&raw mut ht_obj)
    {
        // DCHECK((isolate)->has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate_4).exception().base.base.base);
    }
    check_unless_fuzzing!(is_js_array_buffer(ht_obj.deref_object()), c"IsJSArrayBuffer(*ht_obj)");
    let ht_buffer = cast::<JSArrayBuffer, Object, _, Handle<JSArrayBuffer>>(ht_obj);
    let ht_length = JSArrayBuffer::byte_length(ht_buffer.arrow().arrow()) as u32;
    let ht_data = JSArrayBuffer::backing_store(ht_buffer.arrow().arrow()) as *mut u8;
    let handler_table = DirectHandle::from_handle(FactoryBase::<Factory>::new_trusted_byte_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ht_length,
        AllocationType::Trusted,
    ));
    rt::memcpy(
        PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(handler_table.arrow().arrow().arrow()
            as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>) as *mut rt::c_void,
        ht_data as *const rt::c_void,
        ht_length as usize,
    );
    let mut frame_size: i32 = 0;
    let isolate_5 = isolate;
    if !Maybe::<i32>::to_i32(&get_int_property(c"frame_size".as_ptr()), &raw mut frame_size) {
        // DCHECK((isolate)->has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate_5).exception().base.base.base);
    }
    let mut parameter_count: i32 = 0;
    let isolate_6 = isolate;
    if !Maybe::<i32>::to_i32(&get_int_property(c"parameter_count".as_ptr()), &raw mut parameter_count) {
        // DCHECK((isolate)->has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate_6).exception().base.base.base);
    }
    let mut max_arguments: i32 = 0;
    let isolate_7 = isolate;
    if !Maybe::<i32>::to_i32(&get_int_property(c"max_arguments".as_ptr()), &raw mut max_arguments) {
        // DCHECK((isolate)->has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate_7).exception().base.base.base);
    }
    let mut incoming_reg_index: i32 = 0;
    let isolate_8 = isolate;
    if !Maybe::<i32>::to_i32(
        &get_int_property(c"incoming_new_target_or_generator_register".as_ptr()),
        &raw mut incoming_reg_index,
    ) {
        // DCHECK((isolate)->has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate_8).exception().base.base.base);
    }
    let length = JSArrayBuffer::byte_length(bytecode_buffer.arrow().arrow()) as i32;
    let raw_bytecodes = JSArrayBuffer::backing_store(bytecode_buffer.arrow().arrow()) as *const u8;
    let new_bytecode = FactoryBase::<Factory>::new_bytecode_array::<Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        length,
        raw_bytecodes,
        frame_size,
        parameter_count as u16,
        max_arguments as u16,
        constant_pool,
        handler_table,
    );
    BytecodeArray::set_incoming_new_target_or_generator_register(
        new_bytecode.arrow().arrow(),
        Register::new(incoming_reg_index),
    );
    rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"Runtime_InstallBytecode".as_ptr()));
    BytecodeVerifier::verify(IsolateForSandbox::new(isolate), new_bytecode, zone);
    if V8_FLAGS.print_bytecode.to_value() {
        printf(c"%%InstallBytecode:\n".as_ptr(), rt::va!());
        rt::object!(os = StdoutStream::construct());
        BytecodeArray::disassemble(new_bytecode.arrow().arrow(), os as *mut ostream);
        ostream::shl(os as *mut ostream, Some(flush));
    }
    let shared = DirectHandle::with_object(JSFunction::shared(function.arrow().arrow().arrow()), isolate);
    if SharedFunctionInfo::is_compiled(shared.arrow().arrow().arrow()) {
        SharedFunctionInfo::discard_compiled(isolate, shared);
    }
    SharedFunctionInfo::set_bytecode_array(shared.arrow().arrow().arrow(), new_bytecode.deref());
    if JSFunction::has_attached_optimized_code(function.arrow().arrow().arrow(), IsolateForSandbox::new(isolate)) {
        Deoptimizer::deoptimize_function(
            function.deref(),
            LazyDeoptimizeReason::Testing,
            JSFunction::code(function.arrow().arrow().arrow(), IsolateForSandbox::new(isolate)),
        );
    }
    JSFunction::update_code(
        function.arrow().arrow().arrow(),
        isolate,
        Builtins::code_handle(Isolate::builtins(isolate), builtin::InterpreterEntryTrampoline).deref(),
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
    pub unsafe fn destroy(this: *mut Self) {
        vector::destroy(&raw mut (*this).header_and_trusted_section);
        vector::destroy(&raw mut (*this).source);
    }
}

rt::forward!(CodeCacheForTesting as New: new() -> Self = Self::new);
rt::forward!(CodeCacheForTesting as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl CodeCacheForTesting {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::CodeCacheForTesting;
}

/// Compiles and serializes a script. Returns {cache, untrusted}: a handle to the
/// header and trusted section, and a copy of the untrusted section, for
/// %consume_code_cache.
pub unsafe fn runtime_get_code_cache(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Compiles and serializes a script. Returns {cache, untrusted}: a handle to the
    // header and trusted section, and a copy of the untrusted section, for
    // %consume_code_cache.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_code_cache_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_code_cache_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !FlagValues::CODE_CACHE_FUZZING.to_value() {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"v8_flags.code_cache_fuzzing".as_ptr()));
        }
    }
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    let source = String::flatten_isolate::<_, Handle<ConsString>>(isolate, args.at::<String>(0), AllocationType::Young);
    let script_details = ScriptDetails::new();
    let mut compilation_details = CompilationDetails::new();
    let mut shared = DirectHandle::<SharedFunctionInfo>::new();
    if !Compiler::get_shared_function_info_for_script(
        isolate,
        source,
        &raw const script_details,
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheNoReason,
        NativesFlag::NOT_NATIVES_CODE,
        &raw mut compilation_details,
    )
    .to_handle(&raw mut shared)
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::with_ptr(CodeSerializer::serialize(isolate, handle::<SharedFunctionInfo, Tagged<SharedFunctionInfo>>(shared.deref(), isolate))));
    if !cached_data.to_bool() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let cache = ConstVector::with_data((*cached_data.arrow()).data, (*cached_data.arrow()).length as usize);
    let untrusted_payload = CodeSerializer::untrusted_payload_for_testing(cache);
    rt::scoped!(shared_ptr<CodeCacheForTesting>, entry = make_shared::<CodeCacheForTesting>());
    let source_length = String::length(source.arrow().arrow());
    vector::resize(&raw mut (*entry.arrow()).source, source_length as usize);
    String::write_to_flat(source.deref(), vector::data_mut(&raw mut (*entry.arrow()).source), 0, source_length);
    vector::assign_first(
        &raw mut (*entry.arrow()).header_and_trusted_section,
        cache.begin(),
        untrusted_payload.begin(),
    );
    let estimated_size = vector::size(&raw const (*entry.arrow()).header_and_trusted_section)
        .wrapping_add(vector::size(&raw const (*entry.arrow()).source).wrapping_mul(size_of::<u16>()));
    let managed = DirectHandle::from_handle(CppGCManaged::<CodeCacheForTesting>::create(
        isolate,
        estimated_size,
        <shared_ptr<CodeCacheForTesting>>::new_move(&raw mut entry),
        AllocationType::Young,
    ));
    let untrusted = Factory::new_js_array_buffer_and_backing_store(
        Isolate::factory(isolate),
        untrusted_payload.size(),
        InitializedFlag::new(false),
        AllocationType::Young,
    )
    .to_handle_checked();
    rt::memcpy(
        JSArrayBuffer::backing_store(untrusted.arrow().arrow()),
        untrusted_payload.begin() as *const rt::c_void,
        untrusted_payload.size(),
    );
    let result = Factory::new_js_object(
        Isolate::factory(isolate),
        DirectHandle::from_handle(Isolate::object_function(isolate)),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    JSObject::add_property_str(
        isolate,
        DirectHandle::from_handle(result),
        c"cache".as_ptr(),
        DirectHandle::<Object>::from_direct_handle_code_cache_for_testing(managed),
        NONE,
    );
    JSObject::add_property_str(
        isolate,
        DirectHandle::from_handle(result),
        c"untrusted".as_ptr(),
        DirectHandle::from_handle_js_array_buffer(untrusted),
        NONE,
    );
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

/// Consumes the header and trusted section of a %GetCodeCache result with the
/// given untrusted section, and runs the script. Returns its completion value,
/// or undefined if the cache was rejected.
pub unsafe fn runtime_consume_code_cache(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Consumes the header and trusted section of a %GetCodeCache result with the
    // given untrusted section, and runs the script. Returns its completion value,
    // or undefined if the cache was rejected.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_consume_code_cache_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_consume_code_cache_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !FlagValues::CODE_CACHE_FUZZING.to_value() {
        if V8_FLAGS.fuzzing.to_value() {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        } else {
            v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"v8_flags.code_cache_fuzzing".as_ptr()));
        }
    }
    check_unless_fuzzing!(args.length() == 2, c"args.length() == 2");
    check_unless_fuzzing!(is_cpp_gc_managed_base(args.index(0)), c"IsCppGCManagedBase(args[0])");
    check_unless_fuzzing!(is_js_array_buffer(args.index(1)), c"IsJSArrayBuffer(args[1])");
    // Checks that the handle refers to a CodeCacheForTesting.
    rt::scoped!(
        CppGCManagedPtr<CodeCacheForTesting>,
        entry = CppGCManaged::ptr::<{ TypeIdForManaged::<CodeCacheForTesting>::VALUE as u32 }>(
            cast::<CppGCManaged<CodeCacheForTesting>, Object, _, Tagged<CppGCManaged<CodeCacheForTesting>>>(
                args.index(0)
            )
            .arrow()
        )
    );
    let buffer = DirectHandle::from_handle(args.at::<JSArrayBuffer>(1));
    let source = DirectHandle::<String>::from_handle(
        Factory::new_string_from_two_byte(
            Isolate::factory(isolate),
            vector_of(&raw mut (*CppGCManagedPtr::arrow_mut(&raw mut entry)).source).to_vector(),
            AllocationType::Young,
        )
        .to_handle_checked(),
    );
    // Copy the untrusted section out of the sandbox first.
    rt::object!(vector<u8, allocator<u8>>, cache = CodeSerializer::with_untrusted_payload_for_testing(vector_of(&raw mut (*CppGCManagedPtr::arrow_mut(&raw mut entry)).header_and_trusted_section).to_vector(), ConstVector::with_data(JSArrayBuffer::backing_store(buffer.arrow().arrow().arrow()) as *const u8, JSArrayBuffer::get_byte_length(buffer.arrow().arrow().arrow()))));
    let maybe_shared: MaybeDirectHandle<SharedFunctionInfo> = {
        rt::object!(
            guarded_cache = GuardedCodeCacheForTesting::construct(vector::data_mut(cache), vector::size(cache) as i32)
        );
        rt::object!(
            cached_data = AlignedCachedData::construct(
                GuardedCodeCacheForTesting::data(guarded_cache),
                GuardedCodeCacheForTesting::length(guarded_cache)
            )
        );
        let script_details = ScriptDetails::new();
        CodeSerializer::deserialize(isolate, cached_data, source, &raw const script_details, MaybeDirectHandle::new())
    };
    let mut shared = DirectHandle::<SharedFunctionInfo>::new();
    if !maybe_shared.to_handle(&raw mut shared) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // Run it like a script: calling the top-level function directly would skip
    // setting up the script context.
    let function: DirectHandle<JSFunction> = {
        rt::local!(
            t = JSFunctionBuilder::construct(
                isolate,
                shared,
                DirectHandle::<contexts::Context>::from_handle_native_context(Isolate::native_context(isolate))
            )
        );
        DirectHandle::from_handle(JSFunctionBuilder::build(t))
    };
    return_result_or_failure_2!(
        isolate,
        Execution::call_script(
            isolate,
            function,
            DirectHandle::<Object>::from_handle_js_global_proxy(Isolate::global_proxy(isolate)),
            DirectHandle::from_handle_fixed_array(FactoryBase::<Factory>::empty_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ))
        )
    );
}

pub unsafe fn runtime_allocate_heap_number_with_value(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_allocate_heap_number_with_value_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_allocate_heap_number_with_value_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let result = Object::to_number::<_, MaybeHandle<Number>, Handle<Number>>(
        isolate,
        handle::<Object, TaggedObject>(args.index(0), isolate),
    );
    let mut result_handle = DirectHandle::<Number>::new();
    if !result.to_handle_direct_handle(&raw mut result_handle) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // Force HeapNumber, even if the value is representable as a Smi.
    if is_smi_object(result_handle.deref_2().base) {
        return TaggedObject::from_tagged_impl(
            FactoryBase::<Factory>::new_heap_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Smi::to_int(result_handle.deref_2().base) as f64,
            )
            .deref()
            .base
            .base,
        );
    }
    result_handle.deref_2().base
}

/// Blocks the background compiler (or other background tasks) at the specified
/// synchronization point. The task will remain blocked until %Resume is called.
/// This is primarily used for deterministically testing race conditions.
pub unsafe fn runtime_block_at(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Blocks the background compiler (or other background tasks) at the specified
    // synchronization point. The task will remain blocked until %Resume is called.
    // This is primarily used for deterministically testing race conditions.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_block_at_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_block_at_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(
        V8_FLAGS.allow_natives_syntax.to_value() || V8_FLAGS.allow_natives_for_differential_fuzzing.to_value(),
        c"v8_flags.allow_natives_syntax || v8_flags.allow_natives_for_differential_fuzzing"
    );
    // DCHECK_EQ(2, args.length());
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    check_unless_fuzzing!(is_smi_object(args.index(1)), c"IsSmi(args[1])");
    let phase_name = DirectHandle::from_handle(args.at::<String>(0));
    let timeout = TimeDelta::from_milliseconds(args.smi_value_at(1) as isize);
    {
        rt::temp!(t, string);
        SynchronizationPointSupport::request_block_at(
            SynchronizationPointSupport::get(),
            {
                String::to_std_string(t.p(), phase_name.arrow().arrow().arrow());
                t.live()
            },
            timeout,
        );
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

/// Resumes a background compiler (or other background task) that was previously
/// blocked by %block_at at the specified synchronization point.
pub unsafe fn runtime_resume(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Resumes a background compiler (or other background task) that was previously
    // blocked by %block_at at the specified synchronization point.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_resume_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_resume_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(
        V8_FLAGS.allow_natives_syntax.to_value() || V8_FLAGS.allow_natives_for_differential_fuzzing.to_value(),
        c"v8_flags.allow_natives_syntax || v8_flags.allow_natives_for_differential_fuzzing"
    );
    // DCHECK_EQ(1, args.length());
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    let phase_name = DirectHandle::from_handle(args.at::<String>(0));
    let success: bool = {
        rt::temp!(t, string);
        SynchronizationPointSupport::resume(
            SynchronizationPointSupport::get(),
            string::to_basic_string_view({
                String::to_std_string(t.p(), phase_name.arrow().arrow().arrow());
                t.live()
            }),
        )
    };
    TaggedObject::from_tagged_impl(Heap::to_boolean(Isolate::heap_mut(isolate), success).base.base)
}

/// Waits until the given synchronization point is reached. Throws an exception
/// if the point is not armed or if a timeout is reached. The timeout is
/// provided in milliseconds.
pub unsafe fn runtime_wait_until_blocked(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Waits until the given synchronization point is reached. Throws an exception
    // if the point is not armed or if a timeout is reached. The timeout is
    // provided in milliseconds.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wait_until_blocked_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wait_until_blocked_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(
        V8_FLAGS.allow_natives_syntax.to_value() || V8_FLAGS.allow_natives_for_differential_fuzzing.to_value(),
        c"v8_flags.allow_natives_syntax || v8_flags.allow_natives_for_differential_fuzzing"
    );
    // DCHECK_EQ(2, args.length());
    check_unless_fuzzing!(is_string(args.index(0)), c"IsString(args[0])");
    check_unless_fuzzing!(is_smi_object(args.index(1)), c"IsSmi(args[1])");
    let phase_name = DirectHandle::from_handle(args.at::<String>(0));
    let mut timeout = TimeDelta::from_milliseconds(args.smi_value_at(1) as isize);
    rt::object!(string, phase_name_str = String::to_std_string(phase_name.arrow().arrow().arrow()));
    let mut success = false;
    LocalHeap::execute_while_parked(
        Isolate::main_thread_local_heap(isolate),
        RuntimeWaitUntilBlockedImplClosure { success: &raw mut success, phase_name_str, timeout: &raw mut timeout },
    );
    TaggedObject::from_tagged_impl(Heap::to_boolean(Isolate::heap_mut(isolate), success).base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeWaitUntilBlockedImplClosure {
    pub success: *mut bool,
    pub phase_name_str: *mut string,
    pub timeout: *mut TimeDelta,
}

impl RuntimeWaitUntilBlockedImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).success = SynchronizationPointSupport::wait_until_blocked(
            SynchronizationPointSupport::get(),
            string::to_basic_string_view((*this).phase_name_str),
            *(*this).timeout,
        );
    }
}

rt::forward!(RuntimeWaitUntilBlockedImplClosure as Call: call(this: *const Self) = Self::call);

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/runtime/runtime_test.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
