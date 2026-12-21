// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/objects-inl.h, src/objects/objects.cc, src/objects/objects.h

use std::marker::PhantomData;
use std::ptr;
use crate::instance_types;
use crate::copies::src::base::overflowing_math::negate_with_wraparound;
use crate::imports::stdout;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just, just_copy, nothing};
use crate::include::v8_object::SideEffectType;
use crate::include::v8_promise::{PromiseHookType, PromiseRejectEvent, PromiseState};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{UnwrapIterImplFalse, sort_with_comp};
use crate::lib::array::{array, array_2};
use crate::lib::atomic::{MEMORY_ORDER_RELEASE, atomic_thread_fence};
use crate::lib::functional::__hash_impl;
use crate::lib::math::isnan_f64;
use crate::lib::memory::allocator;
use crate::lib::optional::optional_3;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::VectorSharedFunctionInfoTagged;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::atomic_utils::{AsAtomic16, AsAtomic32, AsAtomicImplCastHelperStrongAlias};
use crate::src::base::bit_field::{BIT_FIELD_SIZE_20, BitField};
use crate::src::base::bounds::is_in_range_2;
use crate::src::base::flags::{Flags, GCFlags};
use crate::src::base::logging::{
    check, check_7, check_eq, check_eq_3, check_gt_2, check_le, check_lt, dcheck, unreachable, v8_fatal,
};
use crate::src::base::macros::bit_cast;
use crate::src::base::numbers::double::double_to_uint64;
use crate::src::base::strong_alias::{
    AllowAllocation, InSharedSpace, JSDispatchHandle, PerformHeapLimitCheck, SafeHeapObjectSize, SharedFlag,
};
use crate::src::base::vector::{Vector, vector_of_2, vector_of_with_size};
use crate::src::builtins::accessors::Accessors;
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::builtins_promise::PromiseBuiltins;
use crate::src::common::assert_scope::{DisallowGarbageCollection, DisallowJavascriptExecution};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationAlignment, AllocationHint, AllocationSpace, AllocationType,
    CONTIGUOUS_READ_ONLY_RESERVATION_SIZE, EXTERNAL_BIGINT64_ARRAY, EXTERNAL_BIG_UINT64_ARRAY, GarbageCollectionReason,
    HeapObjectReferenceType, InterceptorResult, LanguageMode, MAX_INT, MAX_SAFE_INTEGER, MAX_UINT32, MIN_INT,
    MinimumCapacity, NewJSObjectType, RELAXED_LOAD, RELAXED_STORE, RELEASE_STORE, RelaxedLoadTag, ShouldThrow,
    StoreOrigin, ToPrimitiveHint, is_any_writable_shared_space, is_shared_allocation_type, is_sloppy,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::operation::Operation;
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::compiler::operator::OpShl;
use crate::src::copies::base::bits::count_leading_zeros_u32;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{JavaScriptFrame, StackFrameIterator};
use crate::src::execution::isolate::{
    Isolate, SaveAndSwitchContext, StackLimitCheck, assign_return_on_exception, assign_return_on_exception_2,
    assign_return_on_exception_5, assign_return_on_exception_6, maybe_return, maybe_return_null,
    return_exception_if_exception, return_failure, return_failure_2, return_on_exception_2, stack_check,
    throw_new_error, throw_new_error_2, throw_new_error_4,
};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::ErrorUtils;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleVector, Handle, Handle_2, direct_handle_tagged, handle, indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::{ArrayStorageAllocationMode, JSFunctionBuilder};
use crate::src::heap::factory_base::NumberCacheMode;
use crate::src::heap::heap::{GCFlag, Heap};
use crate::src::heap::heap_layout::{AllowFrom, HeapLayout};
use crate::src::heap::heap_write_barrier::{WriteBarrier, WriteBarrierModeScope};
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::numbers::conversions;
use crate::src::numbers::conversions::{double_to_int32, double_to_integer, double_to_uint32, fast_d2_i, fast_i2_d};
use crate::src::objects::{dictionary, heap_object, instance_type};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessCheckInfo, AccessorInfo};
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    CastTraitsHeapObject, CastTraitsImpl, CastTraitsImplUnion, cast, cast_ptr, try_cast, try_cast_direct_handle,
    unchecked_cast_ptr,
};
use crate::src::objects::code::Code;
use crate::src::objects::compilation_cache_table::{CompilationCacheShape, CompilationCacheTable};
use crate::src::objects::contexts::{Context, NativeContext, ScriptContextTable};
use crate::src::objects::debug_objects::CoverageInfo;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::{DescriptorArray, DescriptorArrayFlags, EnumCache, FastIterableState};
use crate::src::objects::dictionary::{
    BaseDictionaryShape, BaseNameDictionary, BaseNameDictionaryShape, DO_HASH_SPREADING, DetailsAt, DetailsAtPut,
    Dictionary, EnumIndexComparator, GlobalDictionary, GlobalDictionaryShape, HAS_DETAILS, NameDictionary,
    NameDictionaryFlags, NameDictionaryShape, NumberDictionary, NumberDictionaryBaseShape, NumberDictionaryShape,
    Shrink, SimpleNameDictionary, SimpleNameDictionaryShape, SimpleNumberDictionary, SimpleNumberDictionaryShape,
    ValueAt,
};
use crate::src::objects::elements_kind::{
    ElementsKind, is_bigint_typed_array_elements_kind, is_fast_packed_elements_kind, is_holey_elements_kind,
    is_more_general_elements_kind_transition,
};
use crate::src::objects::embedder_data_array::EmbedderDataArray;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata, FeedbackVector};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{
    ArrayList, DEFAULT_MODE, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase,
    TrustedFixedArray, TrustedWeakFixedArray, WeakArrayList, WeakFixedArray, WeakHomomorphicFixedArray,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray, TrustedByteArray};
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::hash_table::{
    BaseShape, ELEMENTS_START_INDEX, ENTRY_KEY_INDEX, ENTRY_SIZE, EphemeronHashTable, EphemeronHashTableShape,
    FirstProbe, Hash, HashTable, HashTableBase, IsMatch, MAX_CAPACITY, MAX_CAPACITY_2, MIN_CAPACITY_FOR_OLD_GROWTH,
    MIN_SHRINK_CAPACITY, NameToIndexHashTable, NameToIndexShape, New, ObjectHashSet, ObjectHashSetShape,
    ObjectHashTable, ObjectHashTableBase, ObjectHashTableShape, ObjectHashTableShapeBase, ObjectMultiHashTableBase,
    ObjectMultiHashTableShape, ObjectTwoHashTable, RegisteredSymbolTable, RegisteredSymbolTableShape, Unwrap,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    CAGE, CastTraitsAccessorPair, FIRST, HeapObject, LENGTH, TAG, eq, is_accessor_info, is_accessor_pair,
    is_accessor_pair_heap_object, is_allocation_site_heap_object, is_atom_regexp_data, is_bigint,
    is_bigint_heap_object, is_bytecode_array, is_bytecode_array_heap_object, is_code, is_code_heap_object,
    is_context_cell, is_cpp_gc_managed_base_heap_object, is_data_handler_heap_object, is_function_template_info,
    is_hash_table, is_heap_number, is_heap_number_heap_object, is_hole, is_instruction_stream, is_interpreter_data,
    is_interpreter_data_heap_object, is_ir_regexp_data, is_js_arguments_object_heap_object, is_js_array,
    is_js_array_buffer, is_js_array_buffer_heap_object, is_js_array_heap_object, is_js_array_iterator,
    is_js_async_function_object, is_js_bound_function, is_js_date_heap_object, is_js_function,
    is_js_function_heap_object, is_js_function_or_bound_function_or_wrapped_function,
    is_js_function_or_bound_function_or_wrapped_function_heap_object, is_js_generator_object,
    is_js_generator_object_heap_object, is_js_global_object, is_js_global_object_heap_object,
    is_js_global_proxy_heap_object, is_js_map_heap_object, is_js_map_iterator_heap_object, is_js_object,
    is_js_object_heap_object, is_js_primitive_wrapper_heap_object, is_js_promise, is_js_promise_heap_object,
    is_js_proxy, is_js_proxy_heap_object, is_js_receiver, is_js_receiver_heap_object, is_js_regexp_heap_object,
    is_js_set_heap_object, is_js_set_iterator_heap_object, is_js_typed_array, is_js_typed_array_heap_object,
    is_js_weak_map_heap_object, is_js_weak_set_heap_object, is_js_wrapped_function, is_map, is_module, is_name,
    is_name_heap_object, is_native_context_heap_object, is_object_boilerplate_description_heap_object,
    is_promise_reaction, is_property_cell, is_regexp_data, is_regexp_data_heap_object, is_shared_function_info,
    is_shared_function_info_heap_object, is_source_text_module_heap_object, is_string, is_string_heap_object,
    is_symbol, is_synthetic_module, is_template_info_heap_object, is_trusted_byte_array,
    is_trusted_byte_array_heap_object, is_trusted_fixed_array, is_trusted_object, is_uncompiled_data_heap_object,
    is_uncompiled_data_with_preparse_data, is_uncompiled_data_with_preparse_data_and_job,
    is_uncompiled_data_with_preparse_data_heap_object, is_uncompiled_data_without_preparse_data_heap_object,
    is_uncompiled_data_without_preparse_data_with_job, is_uninitialized_heap_number, is_wasm_array,
    is_wasm_capi_function_data, is_wasm_custom_map, is_wasm_dispatch_table, is_wasm_exported_function_data,
    is_wasm_exported_function_data_heap_object, is_wasm_func_ref, is_wasm_function_data, is_wasm_import_data,
    is_wasm_import_data_heap_object, is_wasm_instance_object, is_wasm_module_object, is_wasm_object_heap_object,
    is_wasm_struct, is_wasm_trusted_instance_data, object_at, type_of, word,
};
use crate::src::objects::hole::Hole;
use crate::src::objects::instance_type::{
    IS_NOT_STRING_MASK, InstanceType, SEQ_ONE_BYTE_STRING_TAG, STRING_REPRESENTATION_AND_ENCODING_MASK, STRING_TAG,
    is_js_api_object, is_js_receiver_map, is_oddball, is_scope_info, is_script, is_template_info,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_collection::{JSMap, JSSet, JSWeakCollection};
use crate::src::objects::js_disposable_stack::{DisposableStackState, JSDisposableStackBase};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSWrappedFunction};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{
    JSGlobalObject, JSGlobalProxy, JSObject, JSPrimitiveWrapper, JSReceiver, should_convert_to_slow_elements_js_object,
};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::{AccessKind, JSProxy};
use crate::src::objects::literal_objects::{ObjectBoilerplateDescription, PrototypeSharedClosureInfo};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState, PropertyKey};
use crate::src::objects::map::{Map, is_primitive};
use crate::src::objects::map_word::MapWord;
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::microtask::CallableTask;
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace};
use crate::src::objects::name::{Name, PrivateSymbolKind, Symbol};
use crate::src::objects::number_string_cache::DoubleStringCache;
use crate::src::objects::object_predicates::{is_heap_object, is_number, is_shared, is_smi_object};
use crate::src::objects::objects_body_descriptors::BodyDescriptorBase;
use crate::src::objects::oddball::{CastTraitsNull, Null, Oddball, Undefined, is_boolean, is_boolean_heap_object};
use crate::src::objects::oddball_predicates::{
    is_any_hole, is_arguments_marker_object, is_basic_block_counters_marker_object, is_exception_hole_object,
    is_hash_table_hole_object, is_null_object, is_null_or_undefined, is_optimized_out_object, is_optimized_out_tagged,
    is_promise_hole_object, is_property_cell_hole_object, is_self_reference_marker_object, is_stale_register_object,
    is_tdz_hole_object, is_termination_exception_object, is_the_hole_object, is_the_hole_tagged, is_true_object,
    is_undefined, is_undefined_object, is_uninitialized_hole_object, is_uninitialized_hole_tagged,
    is_wasm_null_heap_object,
};
use crate::src::objects::ordered_hash_table::{
    OrderedHashMap, OrderedHashSet, OrderedHashTable, SmallOrderedHashMap, SmallOrderedHashSet,
    SmallOrderedHashTableImpl, SmallOrderedNameDictionary,
};
use crate::src::objects::promise::{
    PromiseFulfillReactionJobTask, PromiseReaction, PromiseReactionJobTask, PromiseReactionType,
    PromiseRejectReactionJobTask,
};
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    ABSENT, DONT_DELETE, DONT_ENUM, ENUMERABLE_STRINGS, NONE, ONLY_ENUMERABLE, PRIVATE_NAMES_ONLY, PropertyAttributes,
    PropertyCellType, PropertyConstness, PropertyDetails, PropertyFilter, PropertyKind, PropertyLocation, READ_ONLY,
    Representation, SKIP_STRINGS, SKIP_SYMBOLS,
};
use crate::src::objects::prototype_info::PrototypeUsers;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{PreparseData, SharedFunctionInfo};
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::slots_atomic::AtomicSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    InternalizedString, SeqOneByteString, SeqTwoByteString, SlicedString, String, StringShape,
};
use crate::src::objects::string_set::{StringSet, StringSetShape};
use crate::src::objects::struct_::{AccessorPair, ClassPositions, Struct, Tuple2};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, make_weak};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::{FunctionTemplateInfo, TemplateInfo};
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::turboshaft_types::{TurboshaftFloat64SetType, TurboshaftWord32SetType, TurboshaftWord64SetType};
use crate::src::objects::union::{
    JSAny, JSPrototype, MaybeObject, Number, Numeric, Union, UnionJSFunction, UnionStringHoleUninitializedHeapNumber,
};
use crate::src::objects::visitors::{ObjectVisitor, RootVisitor};
use crate::src::roots::roots::{ReadOnlyRoots, RootsTable, get_read_only_roots};
use crate::src::runtime::runtime_classes::ShallowCopy;
use crate::src::sandbox::sandbox::outside_sandbox;
use crate::src::snapshot::deserializer::RehashBasedOnMap;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::strings::string_stream::StringStream;
use crate::src::utils::memcopy::{BLOCK, copy_block, copy_chars_u16_u16, copy_chars_u8_u16_2, is_on_one_page};
use crate::src::utils::ostreams::OFStream;
use crate::src::utils::utils::{double_to_boolean, smi_hash32, smi_hash64};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmDispatchTable, WasmDispatchTableForImports, WasmNull, WasmStruct, WasmTypeInfo,
};
use crate::test_::cctest::test_code_stub_assembler;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    include::v8_isolate, src::common::globals::SMI_HASH_MASK, src::objects::heap_object::is_fixed_array_heap_object,
    src::objects::heap_object::is_foreign, src::objects::instance_type::is_js_array_map,
    src::objects::property_details::MAX_NUMBER_OF_DESCRIPTORS,
};

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WriteBarrierMode {
    /// Skips write barrier. Used for static write barrier removal. Usually used
    /// for avoiding write barriers on newly allocated objects. This is verified
    /// using WriteBarrier::IsRequired.
    SKIP_WRITE_BARRIER,
    /// Skips the write barrier but is used for runtime write barrier removal. Only
    /// use this through get_write_barrier_mode() which checks at runtime whether the
    /// object resides in the young generation. This allows to remove barriers in
    /// scenarios where static write barrier removal wouldn't be allowed.
    SKIP_WRITE_BARRIER_SCOPE,
    /// Skips the write barrier during GC atomic pause. The GC uses explicit
    /// barriers where needed.
    SKIP_WRITE_BARRIER_FOR_GC,
    /// Skips the write barrier in CSA/Turbofan. Used to skip Turbofan's
    /// verification in the MemoryOptimizer.
    UNSAFE_SKIP_WRITE_BARRIER,
    /// Performs the special ephemeron key write barrier.
    UPDATE_EPHEMERON_KEY_WRITE_BARRIER,
    /// Performs regular write barrier.
    UPDATE_WRITE_BARRIER,
}

impl WriteBarrierMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::UPDATE_WRITE_BARRIER as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// PropertyNormalizationMode is used to specify whether to keep
/// inobject properties when normalizing properties of a JSObject.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PropertyNormalizationMode {
    CLEAR_INOBJECT_PROPERTIES,
    KEEP_INOBJECT_PROPERTIES,
}

/// Indicates whether transitions can be added to a source map or not.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TransitionFlag {
    INSERT_TRANSITION,
    OMIT_TRANSITION,
}

/// Indicates the kind of transition: the target map of the transition
/// either extends the current map with a new property, or it modifies the
/// property that was added last to the current map. Otherwise, it can
/// be a prototype transition, or anything else.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TransitionKindFlag {
    SIMPLE_PROPERTY_TRANSITION,
    PROPERTY_TRANSITION,
    PROTOTYPE_TRANSITION,
    SPECIAL_TRANSITION,
}

/// Instance size sentinel for objects of variable size.
pub const VARIABLE_SIZE_SENTINEL: i32 = 0;

/// Result of an abstract relational comparison of x and y, implemented according
/// to ES6 section 7.2.11 Abstract Relational Comparison.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ComparisonResult {
    /// x < y
    LessThan = -1,
    /// x = y
    Equal = 0,
    /// x > y
    GreaterThan = 1,
    /// at least one of x or y was undefined or NaN
    Undefined = 2,
}

impl OnNonExistent {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::ThrowReferenceError as i32 || number > Self::ReturnUndefined as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OnNonExistent {
    ThrowReferenceError,
    ReturnUndefined,
}

/// The element types selection for create_list_from_array_like.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ElementTypes {
    All,
    StringAndSymbol,
}

/// Currently define_own_property_ignore_attributes invokes the setter
/// interceptor and user-defined setters during define operations,
/// even in places where it makes more sense to invoke the definer
/// interceptor and not invoke the setter: e.g. both the definer and
/// the setter interceptors are called in Object.defineProperty().
/// Define allows us to implement the define semantics correctly
/// in selected locations.
/// TODO(joyee): see if we can deprecate the old behavior.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EnforceDefineSemantics {
    Set,
    Define,
}

/// Object is the abstract superclass for all classes in the
/// object hierarchy.
/// Object does not use any virtual functions to avoid the
/// allocation of the C++ vtable.
/// There must only be a single data member in Object: the Address ptr,
/// containing the tagged heap pointer that this Object instance refers to.
/// For a design overview, see:
/// https://docs.google.com/document/d/1_w49sakC1XM1OptjTurBDqO86NE16FH8LwbeUAtrbCo
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Object {
    pub _empty: u8,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ObjectConversion {
    /// Number = Smi or HeapNumber
    ToNumber,
    /// Numeric = Smi or HeapNumber or BigInt
    ToNumeric,
}

/// For use with std::unordered_set.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectHasher {
    pub _empty: u8,
}

impl ObjectHasher {
    #[inline]
    pub unsafe fn call(self, o: TaggedObject) -> usize {
        __hash_impl::<usize> { _empty: 0, _of: PhantomData }.call(o.ptr() as u32 as usize)
    }
}

/// For use with std::unordered_set/unordered_map when one of the objects may
/// be located outside the main pointer compression cage, for example in
/// trusted space. In this case, we must use full pointer comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyEqualSafe {
    pub _empty: u8,
}

impl KeyEqualSafe {
    #[inline]
    pub unsafe fn call(self, a: TaggedObject, b: TaggedObject) -> bool { a.safe_equals(b.base) }
}

impl ObjectConversion {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::ToNumber as i32 || number > Self::ToNumeric as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Object {
    pub unsafe fn boolean_value_raw(p0: TaggedObject, p1: *mut Isolate) -> bool {
        Self::boolean_value::<Isolate>(p0, Ptr::new(p1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Brief {
    /// {value} is a tagged heap object reference (weak or strong), equivalent to
    /// a MaybeObject's payload. It has a plain Address type to keep #includes
    /// lightweight.
    pub value: usize,
}

impl Brief {
    #[inline]
    pub unsafe fn new<const REF_TYPE: i32>(v: TaggedImpl<REF_TYPE, usize>) -> Self { Self { value: v.ptr() } }
}

#[inline]
pub unsafe fn print(obj: TaggedObject) { short_print(obj, *stdout.p()); }

#[inline]
pub unsafe fn print_with_os(obj: TaggedObject, os: Ptr<ostream>) { short_print_ostream(obj, os); }

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EnsureElementsMode {
    DONT_ALLOW_DOUBLE_ELEMENTS,
    ALLOW_COPIED_DOUBLE_ELEMENTS,
    ALLOW_CONVERTED_DOUBLE_ELEMENTS,
}

impl AccessorComponent {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::ACCESSOR_SETTER as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AccessorComponent {
    ACCESSOR_GETTER,
    ACCESSOR_SETTER,
}

/// Utility superclass for stack-allocated objects that must be updated
/// on gc.  It provides two ways for the gc to update instances, either
/// iterating or updating after gc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Relocatable {
    pub vptr: Ptr<rt::Table>,
    pub isolate: Ptr<Isolate>,
    pub prev: Ptr<Relocatable>,
}

impl Relocatable {
    #[inline(always)]
    pub unsafe fn dyn_iterate_instance(&self, v: Ptr<RootVisitor>) {
        ((*self.p().cast::<Ptr<RelocatableVtable>>()).iterate_instance)(self.p().raw(), v.raw())
    }

    #[inline]
    pub unsafe fn iterate_instance(&self, v: Ptr<RootVisitor>) {}

    #[inline(always)]
    pub unsafe fn dyn_post_garbage_collection(&self) {
        ((*self.p().cast::<Ptr<RelocatableVtable>>()).post_garbage_collection)(self.p().raw())
    }

    #[inline]
    pub unsafe fn post_garbage_collection(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocatableVtable {
    pub destroy: unsafe fn(*mut Relocatable),
    pub delete: unsafe fn(*mut Relocatable),
    pub iterate_instance: unsafe fn(*mut Relocatable, *mut RootVisitor),
    pub post_garbage_collection: unsafe fn(*mut Relocatable),
}

pub static RELOCATABLE_VTABLE: rt::Const<(rt::VTable<RelocatableVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RelocatableVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        iterate_instance: |p0, p1| unsafe { (*p0).iterate_instance(Ptr::new(p1)) },
        post_garbage_collection: |p0| unsafe { (*p0).post_garbage_collection() },
    },
},));

/// This is an RAII helper class to emit a store-store memory barrier when
/// publishing objects allocated in the shared heap.
///
/// This helper must be used in every Factory method that allocates a shared
/// JSObject visible user JS code. This is also used in Object::share_slow when
/// publishing newly shared JS primitives.
///
/// While there is no default ordering guarantee for shared JS objects
/// (e.g. without the use of Atomics methods or postMessage, data races on
/// fields are observable), the internal VM state of a JS object must be safe
/// for publishing so that other threads do not crash.
///
/// This barrier does not provide synchronization for publishing JS shared
/// objects. It only ensures the weaker "do not crash the VM" guarantee.
///
/// In particular, note that memory barriers are invisible to TSAN. When
/// concurrent marking is active, field accesses are performed with relaxed
/// atomics, and TSAN is unable to detect data races in shared JS objects. When
/// concurrent marking is inactive, unordered publishes of shared JS objects in
/// JS code are reported as data race warnings by TSAN.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedObjectSafePublishGuard {
    pub _empty: u8,
}

impl SharedObjectSafePublishGuard {
    #[inline]
    pub unsafe fn destroy(&self) {
        // A release fence is used to prevent store-store reorderings of stores to
        // VM-internal state of shared objects past any subsequent stores (i.e. the
        // publish).
        //
        // On the loading side, we rely on neither the compiler nor the CPU
        // reordering loads that are dependent on observing the address of the
        // published shared object, like fields of the shared object.
        atomic_thread_fence(MEMORY_ORDER_RELEASE);
    }
}

impl rt::Destroy for SharedObjectSafePublishGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedObjectSafePublishGuard) { SharedObjectSafePublishGuard::destroy(&*this) }
}

/// Like `SharedObjectsSafePublishGuard`, but only applies the fence
/// if `apply_fence` is shared. Also, applies TSAN_RELEASE after the release
/// fence to disable TSAN false positives.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedObjectConditionalSafePublishGuard {
    /// Required due to the raw Tagged<HeapObject> below.
    pub no_gc: DisallowGarbageCollection,
    pub object: TaggedHeapObject,
    pub apply_fence: SharedFlag,
}

impl SharedObjectConditionalSafePublishGuard {
    #[inline]
    pub unsafe fn new(object: TaggedHeapObject, apply_fence: SharedFlag) -> Self {
        Self { no_gc: DisallowGarbageCollection::new(), object, apply_fence }
    }

    #[inline]
    pub unsafe fn with_allocation(object: TaggedHeapObject, allocation: AllocationType) -> Self {
        Self {
            no_gc: DisallowGarbageCollection::new(),
            object,
            apply_fence: SharedFlag::new(is_shared_allocation_type(allocation)),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if *self.apply_fence.to_ref() {
            atomic_thread_fence(MEMORY_ORDER_RELEASE);
        }
    }
}

impl rt::Destroy for SharedObjectConditionalSafePublishGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedObjectConditionalSafePublishGuard) {
        SharedObjectConditionalSafePublishGuard::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsAllocationSite {
    pub _empty: u8,
}

rt::forward!(CastTraitsAllocationSite as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsAllocationSite {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_allocation_site_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsBigInt {
    pub _empty: u8,
}

rt::forward!(CastTraitsBigInt as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsBigInt as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsBigInt {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_bigint(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_bigint_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsBoolean {
    pub _empty: u8,
}

rt::forward!(CastTraitsBoolean as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsBoolean as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsBoolean {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_boolean(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_boolean_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsContextCell {
    pub _empty: u8,
}

rt::forward!(CastTraitsContextCell as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);

impl CastTraitsContextCell {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_context_cell(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsCppGCManagedBase {
    pub _empty: u8,
}

rt::forward!(CastTraitsCppGCManagedBase as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsCppGCManagedBase {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_cpp_gc_managed_base_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsDataHandler {
    pub _empty: u8,
}

rt::forward!(CastTraitsDataHandler as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsDataHandler {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_data_handler_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSArgumentsObject {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSArgumentsObject as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsJSArgumentsObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_arguments_object_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSArray {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSArray as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsJSArray as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsJSArray {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_array(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_js_array_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSArrayBuffer {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSArrayBuffer as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsJSArrayBuffer as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsJSArrayBuffer {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_array_buffer(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_js_array_buffer_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSArrayIterator {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSArrayIterator as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsJSArrayIterator {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_array_iterator(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSAsyncFunctionObject {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSAsyncFunctionObject as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsJSAsyncFunctionObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_async_function_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSBoundFunction {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSBoundFunction as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);

impl CastTraitsJSBoundFunction {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_bound_function(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSDate {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSDate as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsJSDate {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_date_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSFunction {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSFunction as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsJSFunction as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsJSFunction {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_function(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_js_function_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSFunctionOrBoundFunctionOrWrappedFunction {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSFunctionOrBoundFunctionOrWrappedFunction as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsJSFunctionOrBoundFunctionOrWrappedFunction {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool {
        is_js_function_or_bound_function_or_wrapped_function_heap_object(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSGeneratorObject {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSGeneratorObject as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsJSGeneratorObject as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsJSGeneratorObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_generator_object(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_js_generator_object_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSGlobalObject {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSGlobalObject as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsJSGlobalObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_global_object_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSGlobalProxy {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSGlobalProxy as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsJSGlobalProxy {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_global_proxy_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSMap {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSMap as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsJSMap {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_map_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSMapIterator {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSMapIterator as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsJSMapIterator {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_map_iterator_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSObject {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSObject as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsJSObject as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsJSObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_object(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_js_object_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSPrimitiveWrapper {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSPrimitiveWrapper as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsJSPrimitiveWrapper {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_primitive_wrapper_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSPromise {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSPromise as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);

impl CastTraitsJSPromise {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_promise(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSReceiver {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSReceiver as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsJSReceiver as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsJSReceiver {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_receiver(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_js_receiver_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSRegExp {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSRegExp as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsJSRegExp {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_regexp_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSSet {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSSet as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsJSSet {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_set_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSSetIterator {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSSetIterator as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsJSSetIterator {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_set_iterator_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSTypedArray {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSTypedArray as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsJSTypedArray as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsJSTypedArray {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_typed_array(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_js_typed_array_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSWeakMap {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSWeakMap as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsJSWeakMap {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_weak_map_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSWeakSet {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSWeakSet as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsJSWeakSet {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_weak_set_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSWrappedFunction {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSWrappedFunction as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);

impl CastTraitsJSWrappedFunction {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_wrapped_function(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsModule {
    pub _empty: u8,
}

rt::forward!(CastTraitsModule as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);

impl CastTraitsModule {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_module(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsNativeContext {
    pub _empty: u8,
}

rt::forward!(CastTraitsNativeContext as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsNativeContext {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_native_context_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsHole {
    pub _empty: u8,
}

rt::forward!(CastTraitsHole as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsHole {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_hole(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsSharedFunctionInfo {
    pub _empty: u8,
}

rt::forward!(CastTraitsSharedFunctionInfo as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsSharedFunctionInfo as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsSharedFunctionInfo {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_shared_function_info(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_shared_function_info_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsSourceTextModule {
    pub _empty: u8,
}

rt::forward!(CastTraitsSourceTextModule as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsSourceTextModule {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_source_text_module_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsSyntheticModule {
    pub _empty: u8,
}

rt::forward!(CastTraitsSyntheticModule as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsSyntheticModule {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_synthetic_module(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsTemplateInfo {
    pub _empty: u8,
}

rt::forward!(CastTraitsTemplateInfo as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsTemplateInfo {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_template_info_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmFuncRef {
    pub _empty: u8,
}

rt::forward!(CastTraitsWasmFuncRef as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);

impl CastTraitsWasmFuncRef {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_wasm_func_ref(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmInstanceObject {
    pub _empty: u8,
}

rt::forward!(CastTraitsWasmInstanceObject as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);

impl CastTraitsWasmInstanceObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_wasm_instance_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmModuleObject {
    pub _empty: u8,
}

rt::forward!(CastTraitsWasmModuleObject as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);

impl CastTraitsWasmModuleObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_wasm_module_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmNull {
    pub _empty: u8,
}

rt::forward!(CastTraitsWasmNull as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsWasmNull {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_wasm_null_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmObject {
    pub _empty: u8,
}

rt::forward!(CastTraitsWasmObject as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsWasmObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_wasm_object_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsObjectBoilerplateDescription {
    pub _empty: u8,
}

rt::forward!(CastTraitsObjectBoilerplateDescription as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_object_boilerplate_description_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsAtomRegExpData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsBytecodeArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsCode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsInstructionStream {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsInterpreterData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsIrRegExpData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsRegExpData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsTrustedByteArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsTrustedFixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsTrustedObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsUncompiledData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsUncompiledDataWithPreparseData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsUncompiledDataWithPreparseDataAndJob {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsUncompiledDataWithoutPreparseData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsUncompiledDataWithoutPreparseDataWithJob {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmCapiFunctionData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmDispatchTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmExportedFunctionData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmFunctionData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmImportData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmTrustedInstanceData {
    pub _empty: u8,
}

rt::forward!(CastTraitsAtomRegExpData as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsBytecodeArray as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsBytecodeArray as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);
rt::forward!(CastTraitsCode as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsCode as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);
rt::forward!(CastTraitsInstructionStream as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsInterpreterData as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsInterpreterData as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);
rt::forward!(CastTraitsIrRegExpData as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsRegExpData as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsRegExpData as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);
rt::forward!(CastTraitsTrustedByteArray as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsTrustedByteArray as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);
rt::forward!(CastTraitsTrustedFixedArray as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsTrustedObject as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsUncompiledData as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsUncompiledDataWithPreparseData as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsUncompiledDataWithPreparseData as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);
rt::forward!(CastTraitsUncompiledDataWithPreparseDataAndJob as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsUncompiledDataWithoutPreparseData as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsUncompiledDataWithoutPreparseDataWithJob as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsWasmCapiFunctionData as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsWasmDispatchTable as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsWasmExportedFunctionData as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsWasmExportedFunctionData as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);
rt::forward!(CastTraitsWasmFunctionData as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsWasmImportData as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsWasmImportData as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);
rt::forward!(CastTraitsWasmTrustedInstanceData as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsAtomRegExpData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_atom_regexp_data(value) }
}

impl CastTraitsBytecodeArray {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_bytecode_array(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_bytecode_array_heap_object(value) }
}

impl CastTraitsCode {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_code(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_code_heap_object(value) }
}

impl CastTraitsInstructionStream {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_instruction_stream(value) }
}

impl CastTraitsInterpreterData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_interpreter_data(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_interpreter_data_heap_object(value) }
}

impl CastTraitsIrRegExpData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_ir_regexp_data(value) }
}

impl CastTraitsRegExpData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_regexp_data(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_regexp_data_heap_object(value) }
}

impl CastTraitsTrustedByteArray {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_trusted_byte_array(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_trusted_byte_array_heap_object(value) }
}

impl CastTraitsTrustedFixedArray {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_trusted_fixed_array(value) }
}

impl CastTraitsTrustedObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_trusted_object(value) }
}

impl CastTraitsUncompiledData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_uncompiled_data_heap_object(value) }
}

impl CastTraitsUncompiledDataWithPreparseData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_uncompiled_data_with_preparse_data(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool {
        is_uncompiled_data_with_preparse_data_heap_object(value)
    }
}

impl CastTraitsUncompiledDataWithPreparseDataAndJob {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_uncompiled_data_with_preparse_data_and_job(value) }
}

impl CastTraitsUncompiledDataWithoutPreparseData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool {
        is_uncompiled_data_without_preparse_data_heap_object(value)
    }
}

impl CastTraitsUncompiledDataWithoutPreparseDataWithJob {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool {
        is_uncompiled_data_without_preparse_data_with_job(value)
    }
}

impl CastTraitsWasmCapiFunctionData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_wasm_capi_function_data(value) }
}

impl CastTraitsWasmDispatchTable {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_wasm_dispatch_table(value) }
}

impl CastTraitsWasmExportedFunctionData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_wasm_exported_function_data(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool {
        is_wasm_exported_function_data_heap_object(value)
    }
}

impl CastTraitsWasmFunctionData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_wasm_function_data(value) }
}

impl CastTraitsWasmImportData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_wasm_import_data(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_wasm_import_data_heap_object(value) }
}

impl CastTraitsWasmTrustedInstanceData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_wasm_trusted_instance_data(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsOptimizedOut {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsTheHole {
    pub _empty: u8,
}

rt::forward!(CastTraitsOptimizedOut as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsTheHole as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsOptimizedOut {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_optimized_out_tagged(value) }
}

impl CastTraitsTheHole {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_the_hole_tagged(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsFieldType {
    pub _empty: u8,
}

impl CastTraitsFieldType {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool {
        value.eq(FieldType::none().base.base) || value.eq(FieldType::any().base.base) || is_map(value)
    }
}

rt::forward!(CastTraitsFieldType as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);

impl HeapObject {
    /// Atomically reads a field using relaxed memory ordering. Can only be used
    /// with integral types whose size is <= TAGGED_SIZE (to guarantee alignment).
    #[inline]
    pub unsafe fn relaxed_read_field(&self, offset: usize) -> u32 {
        // Pointer compression causes types larger than TAGGED_SIZE to be
        // unaligned. Atomic loads must be aligned.
        // DCHECK_IMPLIES(COMPRESS_POINTERS_BOOL, sizeof(T) <= TAGGED_SIZE);
        AsAtomic32::relaxed_load_i32(Ptr::new(self.field_address(offset) as *mut i32)) as u32
    }

    /// Atomically writes a field using relaxed memory ordering. Can only be used
    /// with integral types whose size is <= TAGGED_SIZE (to guarantee alignment).
    #[inline]
    pub unsafe fn relaxed_write_field_i16(&self, offset: usize, value: i16) {
        // Pointer compression causes types larger than TAGGED_SIZE to be
        // unaligned. Atomic stores must be aligned.
        // DCHECK_IMPLIES(COMPRESS_POINTERS_BOOL, sizeof(T) <= TAGGED_SIZE);
        AsAtomic16::relaxed_store_2(Ptr::new(self.field_address(offset) as *mut i16), value);
    }

    #[inline]
    pub unsafe fn relaxed_write_field_u32(&self, offset: usize, value: u32) {
        // Pointer compression causes types larger than TAGGED_SIZE to be
        // unaligned. Atomic stores must be aligned.
        // DCHECK_IMPLIES(COMPRESS_POINTERS_BOOL, sizeof(T) <= TAGGED_SIZE);
        AsAtomic32::relaxed_store_2(Ptr::new(self.field_address(offset) as *mut i32), value as i32);
    }
}

/// Returns true if obj is guaranteed to be a read-only object or a specific
/// (small) Smi. If the method returns false, we need more checks for RO space
/// objects or Smis. This can be used for a fast RO space/Smi check which are
/// objects for e.g. GC than can be exlucded for processing.
#[inline(always)]
pub unsafe fn fast_in_read_only_space_or_small_smi(obj: u32) -> bool {
    // The following assert ensures that the page size check covers all our static
    // roots. This is not strictly necessary and can be relaxed in future as the
    // most prominent static roots are anyways allocated at the beginning of the
    // first page.
    // This optimization requires contiguous compressed RO space to ensure RO
    // space is at the beginning of the cage; otherwise, objects from other spaces
    // could alias with low addresses.
    const {
        assert!(
            ((crate::static_roots::LastAllocatedRoot + 0x3ffff) & 0xfffc0000) as i32 as usize
                <= CONTIGUOUS_READ_ONLY_RESERVATION_SIZE
        )
    };
    (obj as usize) < CONTIGUOUS_READ_ONLY_RESERVATION_SIZE
}

#[inline(always)]
pub unsafe fn fast_in_read_only_space_or_small_smi_maybe_object(
    obj: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    // This check is only valid for objects in the main cage.
    // DCHECK(obj.is_smi() || obj.is_in_main_cage_base());
    fast_in_read_only_space_or_small_smi(V8HeapCompressionScheme::compress_any(obj.ptr()))
}

#[inline(always)]
pub unsafe fn outside_sandbox_or_in_readonly_space(obj: TaggedHeapObject) -> bool {
    outside_sandbox(obj.address()) || MemoryChunk::from_heap_object_heap_object(obj).sandbox_safe_in_read_only_space()
}

#[inline(always)]
pub unsafe fn is_callable(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_callable_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_callable_heap_object(obj: TaggedHeapObject) -> bool { obj.map().is_callable() }

#[inline(always)]
pub unsafe fn is_constructor(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_constructor_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_constructor_heap_object(obj: TaggedHeapObject) -> bool { obj.map().is_constructor() }

#[inline(always)]
pub unsafe fn is_source_text_module_info(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_source_text_module_info_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_source_text_module_info_heap_object(obj: TaggedHeapObject) -> bool {
    obj.map().base.base.eq(get_read_only_roots().module_info_map().base.base.base)
}

#[inline(always)]
pub unsafe fn is_uint8_js_typed_array(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_uint8_js_typed_array_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_uint8_js_typed_array_heap_object(obj: TaggedHeapObject) -> bool {
    if !is_js_typed_array_heap_object(obj) {
        return false;
    }
    let elements_kind = obj.map().elements_kind();
    matches!(elements_kind, ElementsKind::UINT8_ELEMENTS | ElementsKind::RAB_GSAB_UINT8_ELEMENTS)
}

#[inline(always)]
pub unsafe fn is_string_wrapper(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_string_wrapper_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_string_wrapper_heap_object(obj: TaggedHeapObject) -> bool {
    is_js_primitive_wrapper_heap_object(obj)
        && is_string(cast::<JSPrimitiveWrapper, HeapObject, _, Tagged<JSPrimitiveWrapper>>(obj).value().base)
}

#[inline(always)]
pub unsafe fn is_boolean_wrapper(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_boolean_wrapper_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_boolean_wrapper_heap_object(obj: TaggedHeapObject) -> bool {
    is_js_primitive_wrapper_heap_object(obj)
        && is_boolean(cast::<JSPrimitiveWrapper, HeapObject, _, Tagged<JSPrimitiveWrapper>>(obj).value().base)
}

#[inline(always)]
pub unsafe fn is_number_wrapper(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_number_wrapper_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_number_wrapper_heap_object(obj: TaggedHeapObject) -> bool {
    is_js_primitive_wrapper_heap_object(obj)
        && is_number(cast::<JSPrimitiveWrapper, HeapObject, _, Tagged<JSPrimitiveWrapper>>(obj).value().base)
}

#[inline(always)]
pub unsafe fn is_bigint_wrapper(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_bigint_wrapper_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_bigint_wrapper_heap_object(obj: TaggedHeapObject) -> bool {
    is_js_primitive_wrapper_heap_object(obj)
        && is_bigint(cast::<JSPrimitiveWrapper, HeapObject, _, Tagged<JSPrimitiveWrapper>>(obj).value().base)
}

#[inline(always)]
pub unsafe fn is_symbol_wrapper(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_symbol_wrapper_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_symbol_wrapper_heap_object(obj: TaggedHeapObject) -> bool {
    is_js_primitive_wrapper_heap_object(obj)
        && is_symbol(cast::<JSPrimitiveWrapper, HeapObject, _, Tagged<JSPrimitiveWrapper>>(obj).value().base)
}

#[inline(always)]
pub unsafe fn is_string_set(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_string_set_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_string_set_heap_object(obj: TaggedHeapObject) -> bool { is_hash_table(obj) }

impl Object {
    /// https://tc39.es/ecma262/#sec-isarray.  NOT to be confused with %_IsArray.
    #[inline(always)]
    pub unsafe fn is_array(object: DirectHandle<Self, Handle<Self>>) -> Maybe<bool> {
        if is_smi_object(object.deref_object()) {
            return just(false);
        }
        let heap_object = cast::<HeapObject, Self, _, DirectHandle<HeapObject>>(object);
        if is_js_array_heap_object(heap_object.deref_heap_object()) {
            return just(true);
        }
        if !is_js_proxy_heap_object(heap_object.deref_heap_object()) {
            return just(false);
        }
        JSProxy::is_array(cast::<JSProxy, Self, _, _>(object))
    }
}

#[inline(always)]
pub unsafe fn is_undetectable(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_undetectable_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_undetectable_heap_object(obj: TaggedHeapObject) -> bool { obj.map().is_undetectable() }

#[inline(always)]
pub unsafe fn is_access_check_needed(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_access_check_needed_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_access_check_needed_heap_object(obj: TaggedHeapObject) -> bool {
    if is_js_global_proxy_heap_object(obj) {
        let proxy = cast::<JSGlobalProxy, HeapObject, _, Tagged<JSGlobalProxy>>(obj);
        let isolate = Isolate::Current();
        // TODO(ishell): compare security tokens here in order to allow ICs to
        // take fast paths for cross context accesses.
        let global = isolate.context().global_object();
        return proxy.is_detached_from(global);
    }
    obj.map().is_access_check_needed()
}

impl Object {
    /// ES6 section 7.1.5 ToIntegerOrInfinity
    #[inline]
    pub unsafe fn integer_value_direct_handle(
        isolate: Ptr<Isolate>,
        mut input: DirectHandle<Self, Handle<Self>>,
    ) -> Maybe<f64> {
        if !Self::convert_to_number_direct_handle(isolate, input).to_number(input.p()) {
            // DCHECK((isolate)->has_exception());
            return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
        }
        if is_smi_object(input.deref_object()) {
            return just(cast::<Smi, Self, _, TaggedSmi>(input.deref_object()).value() as f64);
        }
        just(double_to_integer(cast::<HeapNumber, Self, _, Tagged<HeapNumber>>(input.deref_object()).value()))
    }

    #[inline]
    pub unsafe fn integer_value_handle(isolate: Ptr<Isolate>, mut input: Handle<Self>) -> Maybe<f64> {
        if !Self::convert_to_number_handle(isolate, input).to_3::<_, Handle<Number>>(input.p()) {
            // DCHECK((isolate)->has_exception());
            return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
        }
        if is_smi_object(input.deref_object()) {
            return just(cast::<Smi, Self, _, TaggedSmi>(input.deref_object()).value() as f64);
        }
        just(double_to_integer(cast::<HeapNumber, Self, _, Tagged<HeapNumber>>(input.deref_object()).value()))
    }

    /// A part of SameValue which handles Number vs. Number case.
    /// Treats NaN == NaN and +0 != -0.
    #[inline]
    pub unsafe fn same_number_value(value1: f64, value2: f64) -> bool {
        // Compare values bitwise, to cover -0 being different from 0 -- we'd need to
        // look at sign bits anyway if we'd done a double comparison, so we may as
        // well compare bitwise immediately.
        let value1_bits = bit_cast::<usize, _>(value1.p());
        let value2_bits = bit_cast::<usize, _>(value2.p());
        if value1_bits == value2_bits {
            return true;
        }
        // same_number_value(NaN, NaN) is true even for NaNs with different bit
        // representations.
        isnan_f64(value1) && isnan_f64(value2)
    }
}

#[inline(always)]
pub unsafe fn is_nan(obj: TaggedObject) -> bool {
    is_heap_number(obj) && isnan_f64(cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(obj).value())
}

#[inline(always)]
pub unsafe fn is_minus_zero(obj: TaggedObject) -> bool {
    is_heap_number(obj) && conversions::is_minus_zero(cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(obj).value())
}

impl Object {
    #[inline]
    pub unsafe fn filter_key(obj: TaggedObject, filter: PropertyFilter) -> bool {
        rt::dcheck!(!is_property_cell(obj));
        if filter == PRIVATE_NAMES_ONLY {
            if !is_symbol(obj) {
                return true;
            }
            return !cast::<Symbol, Self, _, Tagged<Symbol>>(obj).is_any_private_name();
        } else if is_symbol(obj) {
            if (filter & SKIP_SYMBOLS) as i32 != 0 {
                return true;
            }
            if cast::<Symbol, Self, _, Tagged<Symbol>>(obj).is_any_private() {
                return true;
            }
        } else if (filter & SKIP_STRINGS) as i32 != 0 {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn optimal_representation(obj: TaggedObject) -> Representation {
        if is_smi_object(obj) {
            return Representation::smi();
        }
        let heap_object = cast::<HeapObject, Self, _, TaggedHeapObject>(obj);
        if is_uninitialized_hole_tagged(heap_object) {
            return Representation::none();
        }
        if is_heap_number_heap_object(heap_object) {
            return Representation::double();
        }
        Representation::heap_object()
    }

    #[inline]
    pub unsafe fn optimal_elements_kind(obj: TaggedObject) -> ElementsKind {
        if is_smi_object(obj) {
            return ElementsKind::PACKED_SMI_ELEMENTS;
        }
        let heap_object = cast::<HeapObject, Self, _, TaggedHeapObject>(obj);
        if is_heap_number_heap_object(heap_object) {
            return ElementsKind::PACKED_DOUBLE_ELEMENTS;
        }
        // if (is_uninitialized_hole(heap_object)) {
        //   return PACKED_SMI_ELEMENTS;
        // }

        if is_undefined(heap_object) {
            return ElementsKind::HOLEY_DOUBLE_ELEMENTS;
        }
        ElementsKind::PACKED_ELEMENTS
    }

    /// If {allow_coercion} is true, then a Smi will be considered to fit
    /// a Double representation, since it can be converted to a HeapNumber
    /// and stored.
    #[inline]
    pub unsafe fn fits_representation(obj: TaggedObject, representation: Representation, allow_coercion: bool) -> bool {
        if representation.is_smi() {
            return is_smi_object(obj);
        } else if representation.is_double() {
            return if allow_coercion { is_number(obj) } else { is_heap_number(obj) };
        } else if representation.is_heap_object() {
            return is_heap_object(obj);
        } else if representation.is_none() {
            return false;
        }
        true
    }

    // TODO(b/42203211): ToObject, ToString and other conversion methods are
    // templatized by the handle type and by the object type, so that passing a
    // Handle<T> is not ambiguous when T is a subtype of Object (it could be
    // implicitly converted both to Handle<Object> and to DirectHandle<Object>).
    // Here, T should be a subtype of Object, which is enforced by the last
    // template argument and the similar restriction on Handle's constructor. When
    // the migration to DirectHandle is complete, these functions can again accept
    // simply a DirectHandle<Object>.

    /// ES6 section 7.1.13 ToObject
    /// Convert to a JSObject if needed.
    /// native_context is used when creating wrapper object.
    ///
    /// Passing a non-null method_name allows us to give a more informative
    /// error message for those cases where ToObject is being called on
    /// the receiver of a built-in method.
    #[inline]
    pub unsafe fn to_object_object_direct_handle(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self, Handle<Self>>,
        method_name: Ptr<i8>,
    ) -> MaybeDirectHandle<JSReceiver> {
        if is_js_receiver(object.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(cast::<JSReceiver, Self, _, DirectHandle<JSReceiver>>(
                object,
            ));
        }
        MaybeDirectHandle::from_maybe_handle(Self::to_object_impl(isolate, object, method_name))
    }

    #[inline]
    pub unsafe fn to_object_object_handle(
        isolate: Ptr<Isolate>,
        object: Handle<Self>,
        method_name: Ptr<i8>,
    ) -> MaybeHandle<JSReceiver> {
        if is_js_receiver(object.deref_object()) {
            return MaybeHandle::from_handle(cast::<JSReceiver, Self, _, Handle_2<JSReceiver>>(object));
        }
        Self::to_object_impl(isolate, DirectHandle::from_handle(object), method_name)
    }

    #[inline]
    pub unsafe fn to_object_string(
        isolate: Ptr<Isolate>,
        object: DirectHandle<String>,
        method_name: Ptr<i8>,
    ) -> MaybeDirectHandle<JSReceiver> {
        if is_js_receiver_heap_object(object.deref().base) {
            return MaybeDirectHandle::from_direct_handle(cast::<JSReceiver, String, _, DirectHandle<JSReceiver>>(
                object,
            ));
        }
        MaybeDirectHandle::from_maybe_handle(Self::to_object_impl(
            isolate,
            DirectHandle::from_direct_handle(object),
            method_name,
        ))
    }

    #[inline]
    pub unsafe fn to_object_symbol(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Symbol>,
        method_name: Ptr<i8>,
    ) -> MaybeDirectHandle<JSReceiver> {
        if is_js_receiver_heap_object(object.deref().base) {
            return MaybeDirectHandle::from_direct_handle(cast::<JSReceiver, Symbol, _, DirectHandle<JSReceiver>>(
                object,
            ));
        }
        MaybeDirectHandle::from_maybe_handle(Self::to_object_impl(
            isolate,
            DirectHandle::from_direct_handle_symbol(object),
            method_name,
        ))
    }

    #[inline]
    pub unsafe fn to_object_js_any_direct_handle(
        isolate: Ptr<Isolate>,
        object: DirectHandle<JSAny, Handle<JSAny>>,
        method_name: Ptr<i8>,
    ) -> MaybeDirectHandle<JSReceiver> {
        if is_js_receiver(object.deref().base) {
            return MaybeDirectHandle::from_direct_handle(cast::<JSReceiver, JSAny, _, DirectHandle<JSReceiver>>(
                object,
            ));
        }
        MaybeDirectHandle::from_maybe_handle(Self::to_object_impl(
            isolate,
            DirectHandle::from_direct_handle_js_any(object),
            method_name,
        ))
    }

    #[inline]
    pub unsafe fn to_object_js_any_handle(
        isolate: Ptr<Isolate>,
        object: Handle<JSAny>,
        method_name: Ptr<i8>,
    ) -> MaybeHandle<JSReceiver> {
        if is_js_receiver(object.deref().base) {
            return MaybeHandle::from_handle(cast::<JSReceiver, JSAny, _, Handle_2<JSReceiver>>(object));
        }
        Self::to_object_impl(isolate, DirectHandle::from_handle_js_any(object), method_name)
    }

    /// ES6 section 7.1.14 ToPropertyKey
    #[inline]
    pub unsafe fn to_name_direct_handle(
        isolate: Ptr<Isolate>,
        input: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeDirectHandle<Name> {
        if is_name(input.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(cast::<Name, Self, _, DirectHandle<Name>>(input));
        }
        Self::convert_to_name_direct_handle(isolate, input)
    }

    #[inline]
    pub unsafe fn to_name_handle(isolate: Ptr<Isolate>, input: Handle<Self>) -> MaybeHandle<Name> {
        if is_name(input.deref_object()) {
            return MaybeHandle::from_handle(cast::<Name, Self, _, Handle_2<Name>>(input));
        }
        Self::convert_to_name_handle(isolate, input)
    }

    /// ES6 section 7.1.14 ToPropertyKey
    #[inline]
    pub unsafe fn to_property_key(
        isolate: Ptr<Isolate>,
        value: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeDirectHandle<Self> {
        if is_smi_object(value.deref_object())
            || is_name_heap_object(cast::<HeapObject, Self, _, _>(value.deref_object()))
        {
            return MaybeDirectHandle::from_direct_handle_2(value);
        }
        Self::convert_to_property_key_direct_handle(isolate, value)
    }

    /// ES6 section 7.1.1 ToPrimitive
    #[inline]
    pub unsafe fn to_primitive_js_receiver(
        isolate: Ptr<Isolate>,
        input: DirectHandle<JSReceiver>,
        hint: ToPrimitiveHint,
    ) -> MaybeDirectHandle<Self> {
        if is_primitive(TaggedObject::from_tagged_impl(input.deref().base.base)) {
            return MaybeDirectHandle::<Self>::from_direct_handle_js_receiver(input);
        }
        JSReceiver::to_primitive_direct_handle(isolate, cast::<JSReceiver, JSReceiver, _, _>(input), hint)
    }

    #[inline]
    pub unsafe fn to_primitive_object_direct_handle(
        isolate: Ptr<Isolate>,
        input: DirectHandle<Self, Handle<Self>>,
        hint: ToPrimitiveHint,
    ) -> MaybeDirectHandle<Self> {
        if is_primitive(input.deref_object()) {
            return MaybeDirectHandle::from_direct_handle_2(input);
        }
        JSReceiver::to_primitive_direct_handle(isolate, cast::<JSReceiver, Self, _, _>(input), hint)
    }

    #[inline]
    pub unsafe fn to_primitive_object_handle(
        isolate: Ptr<Isolate>,
        input: Handle<Self>,
        hint: ToPrimitiveHint,
    ) -> MaybeHandle<Self> {
        if is_primitive(input.deref_object()) {
            return MaybeHandle::from_handle_2(input);
        }
        JSReceiver::to_primitive_handle(isolate, cast::<JSReceiver, Self, _, _>(input), hint)
    }

    /// ES6 section 7.1.3 ToNumber
    #[inline]
    pub unsafe fn to_number_js_primitive_wrapper(
        isolate: Ptr<Isolate>,
        input: Handle_2<JSPrimitiveWrapper>,
    ) -> MaybeHandle<Number> {
        if is_number(TaggedObject::from_tagged_impl(input.deref().base.base)) {
            // Shortcut.
            return MaybeHandle::from_handle_2(cast::<Number, JSPrimitiveWrapper, _, Handle<Number>>(input));
        }
        Self::convert_to_number_handle(isolate, cast::<Self, JSPrimitiveWrapper, _, _>(input))
    }

    #[inline]
    pub unsafe fn to_number_object_direct_handle(
        isolate: Ptr<Isolate>,
        input: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeDirectHandle<Number> {
        if is_number(input.deref_object()) {
            // Shortcut.
            return MaybeDirectHandle::from_direct_handle_2(cast::<
                Number,
                Self,
                _,
                DirectHandle<Number, Handle<Number>>,
            >(input));
        }
        Self::convert_to_number_direct_handle(isolate, cast::<Self, Self, _, _>(input))
    }

    #[inline]
    pub unsafe fn to_number_object_handle(isolate: Ptr<Isolate>, input: Handle<Self>) -> MaybeHandle<Number> {
        if is_number(input.deref_object()) {
            // Shortcut.
            return MaybeHandle::from_handle_2(cast::<Number, Self, _, Handle<Number>>(input));
        }
        Self::convert_to_number_handle(isolate, cast::<Self, Self, _, _>(input))
    }

    #[inline]
    pub unsafe fn to_numeric_direct_handle(
        isolate: Ptr<Isolate>,
        input: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeDirectHandle<Self> {
        if is_number(input.deref_object()) || is_bigint(input.deref_object()) {
            // Shortcut.
            return MaybeDirectHandle::from_direct_handle_2(input);
        }
        MaybeDirectHandle::from_maybe_direct_handle(Self::convert_to_numeric_direct_handle(
            isolate,
            cast::<Self, Self, _, _>(input),
        ))
    }

    #[inline]
    pub unsafe fn to_numeric_handle(isolate: Ptr<Isolate>, input: Handle<Self>) -> MaybeHandle<Self> {
        if is_number(input.deref_object()) || is_bigint(input.deref_object()) {
            // Shortcut.
            return MaybeHandle::from_handle_2(input);
        }
        MaybeHandle::from_maybe_handle(Self::convert_to_numeric_handle(isolate, cast::<Self, Self, _, _>(input)))
    }

    /// ES6 section 7.1.4 ToInteger
    #[inline]
    pub unsafe fn to_integer_direct_handle(
        isolate: Ptr<Isolate>,
        input: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeDirectHandle<Number> {
        if is_smi_object(input.deref_object()) {
            return MaybeDirectHandle::from_direct_handle_smi(cast::<Smi, Self, _, _>(input));
        }
        Self::convert_to_integer_direct_handle(isolate, cast::<Self, Self, _, _>(input))
    }

    /// ES6 section 7.1.5 ToInt32
    #[inline]
    pub unsafe fn to_int32_direct_handle(
        isolate: Ptr<Isolate>,
        input: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeDirectHandle<Number> {
        if is_smi_object(input.deref_object()) {
            return MaybeDirectHandle::from_direct_handle_smi(cast::<Smi, Self, _, _>(input));
        }
        Self::convert_to_int32_direct_handle(isolate, cast::<Self, Self, _, _>(input))
    }

    #[inline]
    pub unsafe fn to_int32_handle(isolate: Ptr<Isolate>, input: Handle<Self>) -> MaybeHandle<Number> {
        if is_smi_object(input.deref_object()) {
            return MaybeHandle::from_handle_smi(cast::<Smi, Self, _, _>(input));
        }
        Self::convert_to_int32_handle(isolate, cast::<Self, Self, _, _>(input))
    }

    /// ES6 section 7.1.6 ToUint32
    #[inline]
    pub unsafe fn to_uint32_isolate(
        isolate: Ptr<Isolate>,
        input: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeDirectHandle<Number> {
        if is_smi_object(input.deref_object()) && Smi::to_int(input.deref_object()) >= 0 {
            return MaybeDirectHandle::from_direct_handle_smi(cast::<Smi, Self, _, _>(input));
        }
        Self::convert_to_uint32_direct_handle(isolate, cast::<Self, Self, _, _>(input))
    }

    /// ES6 section 7.1.12 ToString
    #[inline]
    pub unsafe fn to_string<T: Copy>(isolate: Ptr<Isolate>, input: Handle_2<T>) -> MaybeHandle<String> {
        if is_string_heap_object(input.deref().base) {
            return MaybeHandle::from_handle(cast::<String, T, _, Handle_2<String>>(input));
        }
        Self::convert_to_string_handle(isolate, cast::<Self, T, _, _>(input))
    }

    /// ECMA-262 9.2.
    pub unsafe fn boolean_value<IsolateT: Copy>(obj: TaggedObject, isolate: Ptr<IsolateT>) -> bool {
        if is_smi_object(obj) {
            return Smi::to_int(obj) != 0;
        }
        // DCHECK(is_heap_object(obj));
        // DCHECK(!is_wasm_null(obj));
        if is_boolean(obj) {
            return is_true_object(obj);
        }
        if is_null_or_undefined(obj) {
            return false;
        }
        if is_undetectable(obj) {
            // Undetectable object is false.
            return false;
        }
        if is_string(obj) {
            return cast::<String, Self, _, Tagged<String>>(obj).length() != 0;
        }
        if is_heap_number(obj) {
            return double_to_boolean(cast::<HeapNumber, Self, _, Tagged<HeapNumber>>(obj).value());
        }
        if is_bigint(obj) {
            return cast::<BigInt, Self, _, Tagged<BigInt>>(obj).to_boolean();
        }
        true
    }

    #[inline]
    pub unsafe fn to_string_object_direct_handle(
        isolate: Ptr<Isolate>,
        input: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeDirectHandle<String> {
        if is_string(input.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(cast::<String, Self, _, DirectHandle<String>>(input));
        }
        Self::convert_to_string_direct_handle(isolate, cast::<Self, Self, _, _>(input))
    }

    pub unsafe fn to_string_plain(p0: *mut Isolate, p1: usize) -> MaybeDirectHandle<String> {
        Self::to_string_object_direct_handle(Ptr::new(p0), rt::same_bytes(p1))
    }

    #[inline]
    pub unsafe fn to_string_object_handle(isolate: Ptr<Isolate>, input: Handle<Self>) -> MaybeHandle<String> {
        if is_string(input.deref_object()) {
            return MaybeHandle::from_handle(cast::<String, Self, _, Handle_2<String>>(input));
        }
        Self::convert_to_string_handle(isolate, cast::<Self, Self, _, _>(input))
    }

    #[inline]
    pub unsafe fn to_string_js_any_handle(isolate: Ptr<Isolate>, input: Handle<JSAny>) -> MaybeHandle<String> {
        if is_string(input.deref().base) {
            return MaybeHandle::from_handle(cast::<String, JSAny, _, Handle_2<String>>(input));
        }
        Self::convert_to_string_handle(isolate, cast::<Self, JSAny, _, _>(input))
    }

    /// ES6 section 7.1.15 ToLength
    #[inline]
    pub unsafe fn to_length(isolate: Ptr<Isolate>, input: DirectHandle<Self, Handle<Self>>) -> MaybeHandle<Self> {
        if is_smi_object(input.deref_object()) {
            let value = Smi::to_int(input.deref_object()).max(0);
            return MaybeHandle::from_handle_smi(handle(Smi::from_int(value), isolate));
        }
        MaybeHandle::from_maybe_handle(Self::convert_to_length(isolate, input))
    }

    /// ES6 section 7.1.17 ToIndex
    #[inline]
    pub unsafe fn to_index_direct_handle(
        isolate: Ptr<Isolate>,
        input: DirectHandle<Self, Handle<Self>>,
        error_index: MessageTemplate,
    ) -> MaybeDirectHandle<Self> {
        if is_smi_object(input.deref_object()) && Smi::to_int(input.deref_object()) >= 0 {
            return MaybeDirectHandle::from_direct_handle_2(input);
        }
        MaybeDirectHandle::from_maybe_direct_handle(Self::convert_to_index_direct_handle(
            isolate,
            cast::<Self, Self, _, _>(input),
            error_index,
        ))
    }

    #[inline]
    pub unsafe fn to_index_handle(
        isolate: Ptr<Isolate>,
        input: Handle<Self>,
        error_index: MessageTemplate,
    ) -> MaybeHandle<Self> {
        if is_smi_object(input.deref_object()) && Smi::to_int(input.deref_object()) >= 0 {
            return MaybeHandle::from_handle_2(input);
        }
        MaybeHandle::from_maybe_handle(Self::convert_to_index_handle(
            isolate,
            cast::<Self, Self, _, _>(input),
            error_index,
        ))
    }
}

impl HeapObject {
    /// JSDispatchHandles.
    ///
    /// These are references to entries in the JSDispatchTable, which contain the
    /// current code for a function.
    ///
    /// TODO(leszeks): Remove after JSFunction is ported to the new layout.
    #[inline]
    pub unsafe fn allocate_and_install_js_dispatch_handle<ObjectType: Copy>(
        host: DirectHandle<ObjectType>,
        offset: usize,
        isolate: Ptr<Isolate>,
        parameter_count: u16,
        code: DirectHandle<Code>,
        mode: WriteBarrierMode,
    ) -> JSDispatchHandle {
        let space =
            isolate.get_js_dispatch_table_space_for(host.arrow().arrow().arrow().cast::<Self>().field_address(offset));
        let handle = isolate.factory().new_js_dispatch_handle(parameter_count, code, space);
        // Use a release_store to ensure that the store of the pointer into the table
        // is not reordered after the store of the handle. Otherwise, other threads
        // may access an uninitialized table entry and crash.
        let location =
            Ptr::new(host.arrow().arrow().arrow().cast::<Self>().field_address(offset) as *mut JSDispatchHandle);
        AsAtomic32::release_store::<_, AsAtomicImplCastHelperStrongAlias>(location, handle);
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_js_dispatch_handle(host.deref().base, handle, mode);
        handle
    }
}

impl JSArray {
    #[inline]
    pub unsafe fn may_have_read_only_length(js_array_map: Tagged<Map>) -> bool {
        rt::dcheck!(is_js_array_map(js_array_map));
        if js_array_map.instance_descriptors().number_of_descriptors() == 0 {
            return true;
        }
        // DCHECK(!js_array_map->is_dictionary_map());
        // Fast path: "length" is the first fast property of arrays with non
        // dictionary properties. Since it's not configurable, it's guaranteed to be
        // the first in the descriptor array.
        let first = InternalIndex::new(0);
        // DCHECK(js_array_map->instance_descriptors()->GetKey(first) == get_read_only_roots().length_string());
        js_array_map.instance_descriptors().get_details(first).is_read_only()
    }

    #[inline]
    pub unsafe fn has_read_only_length(array: DirectHandle<Self>) -> bool {
        let map = array.map();
        // If map guarantees that there can't be a read-only length, we are done.
        if !Self::may_have_read_only_length(map) {
            return false;
        }
        Self::has_read_only_length_slow_path(array)
    }
}

#[inline]
pub unsafe fn is_special_receiver_instance_type(instance_type: InstanceType) -> bool {
    instance_type <= instance_types::LAST_SPECIAL_RECEIVER_TYPE
}

/// This should be in objects/map-inl.h, but can't, because of a cyclic
/// dependency.
#[inline]
pub unsafe fn is_special_receiver_map(map: Tagged<Map>) -> bool {
    let result = is_special_receiver_instance_type(map.instance_type());
    // DCHECK_IMPLIES(!result, !map->has_named_interceptor() && !map->is_access_check_needed());
    result
}

#[inline]
pub unsafe fn is_custom_elements_receiver_instance_type(instance_type: InstanceType) -> bool {
    instance_type <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER
}

/// This should be in objects/map-inl.h, but can't, because of a cyclic
/// dependency.
#[inline]
pub unsafe fn is_custom_elements_receiver_map(map: Tagged<Map>) -> bool {
    is_custom_elements_receiver_instance_type(map.instance_type())
}

impl HeapObject {
    /// Return the write barrier mode for this. Callers of this function
    /// must be able to present a reference to an DisallowGarbageCollection
    /// object as a sign that they are not going to use this function
    /// from code that allocates and thus invalidates the returned write
    /// barrier mode.
    #[inline]
    pub unsafe fn get_write_barrier_mode(&self, ret: Ptr<WriteBarrierModeScope>, promise: DisallowGarbageCollection) {
        WriteBarrier::get_write_barrier_mode_for_object(ret, TaggedHeapObject::from_heap_object(self.p()), promise);
    }

    #[inline]
    pub unsafe fn required_alignment(space: AllocationSpace, map: Tagged<Map>) -> AllocationAlignment {
        Self::required_alignment_in_shared_space(InSharedSpace::new(is_any_writable_shared_space(space)), map)
    }

    #[inline]
    pub unsafe fn required_alignment_in_shared_space(
        in_shared_space: InSharedSpace,
        map: Tagged<Map>,
    ) -> AllocationAlignment {
        // TODO(v8:4153): We should think about requiring double alignment
        // in general for ByteArray, since they are used as backing store for typed
        // arrays now.
        // TODO(ishell, v8:8875): Consider using aligned allocations for BigInt.
        if *in_shared_space.to_ref() {
            let instance_type = map.instance_type() as i32;
            if instance_type == instance_types::WASM_STRUCT_TYPE as i32
                || instance_type == instance_types::WASM_ARRAY_TYPE as i32
                || instance_type == instance_types::WASM_CUSTOM_MAP_TYPE as i32
            {
                // The map of a shared wasm object needs to be in the shared space.
                rt::dcheck!(HeapLayout::in_writable_shared_space(map.base));
                return AllocationAlignment::DoubleAligned;
            }
        }
        AllocationAlignment::TaggedAligned
    }

    #[inline]
    pub unsafe fn get_field_address(&self, field_offset: i32) -> usize { self.field_address(field_offset as usize) }
}

impl Object {
    /// ES6 section 12.9 Relational Operators
    #[inline]
    pub unsafe fn greater_than(
        isolate: Ptr<Isolate>,
        x: DirectHandle<Self, Handle<Self>>,
        y: DirectHandle<Self, Handle<Self>>,
    ) -> Maybe<bool> {
        let result = Self::compare(isolate, x, y);
        if result.is_just() {
            match result.from_just() {
                ComparisonResult::GreaterThan => return just(true),
                ComparisonResult::LessThan | ComparisonResult::Equal | ComparisonResult::Undefined => {
                    return just(false);
                }
            }
        }
        nothing::<bool>()
    }

    #[inline]
    pub unsafe fn greater_than_or_equal(
        isolate: Ptr<Isolate>,
        x: DirectHandle<Self, Handle<Self>>,
        y: DirectHandle<Self, Handle<Self>>,
    ) -> Maybe<bool> {
        let result = Self::compare(isolate, x, y);
        if result.is_just() {
            match result.from_just() {
                ComparisonResult::Equal | ComparisonResult::GreaterThan => return just(true),
                ComparisonResult::LessThan | ComparisonResult::Undefined => return just(false),
            }
        }
        nothing::<bool>()
    }

    #[inline]
    pub unsafe fn less_than(
        isolate: Ptr<Isolate>,
        x: DirectHandle<Self, Handle<Self>>,
        y: DirectHandle<Self, Handle<Self>>,
    ) -> Maybe<bool> {
        let result = Self::compare(isolate, x, y);
        if result.is_just() {
            match result.from_just() {
                ComparisonResult::LessThan => return just(true),
                ComparisonResult::Equal | ComparisonResult::GreaterThan | ComparisonResult::Undefined => {
                    return just(false);
                }
            }
        }
        nothing::<bool>()
    }

    #[inline]
    pub unsafe fn less_than_or_equal(
        isolate: Ptr<Isolate>,
        x: DirectHandle<Self, Handle<Self>>,
        y: DirectHandle<Self, Handle<Self>>,
    ) -> Maybe<bool> {
        let result = Self::compare(isolate, x, y);
        if result.is_just() {
            match result.from_just() {
                ComparisonResult::Equal | ComparisonResult::LessThan => return just(true),
                ComparisonResult::GreaterThan | ComparisonResult::Undefined => return just(false),
            }
        }
        nothing::<bool>()
    }

    /// Returns a non-SMI for JSReceivers, but returns the hash code forp
    /// simple objects.  This avoids a double lookup in the cases where
    /// we know we will add the hash to the JSReceiver if it does not
    /// already exist.
    ///
    /// Despite its size, this needs to be inlined for performance
    /// reasons.
    #[inline]
    pub unsafe fn get_simple_hash(object: TaggedObject) -> TaggedObject {
        if is_smi_object(object) {
            return TaggedObject::from_tagged_impl(Smi::from_int(smi_hash32(Smi::to_int(object) as u32) as i32).base);
        }
        let instance_type = cast::<HeapObject, Self, _, TaggedHeapObject>(object).map().instance_type();
        if instance_type::is_heap_number(instance_type) {
            let num = cast::<HeapNumber, Self, _, Tagged<HeapNumber>>(object).value();
            if isnan_f64(num) {
                return TaggedObject::from_tagged_impl(Smi::from_int(Smi::MAX_VALUE).base);
            }
            // For values in Signed32 range, including -0 (which is considered equal
            // to 0 because collections use same_value_zero), hash the integer form to
            // match the Smi branch above.
            // Check range before conversion to avoid undefined behavior.
            let hash: u32 = if num >= MIN_INT as f64 && num <= MAX_INT as f64 && fast_i2_d(fast_d2_i(num)) == num {
                smi_hash32(fast_d2_i(num) as u32)
            } else {
                smi_hash64(double_to_uint64(num))
            };
            return TaggedObject::from_tagged_impl(Smi::from_int(hash as i32).base);
        } else if instance_type::is_name(instance_type) {
            let hash = cast::<Name, Self, _, Tagged<Name>>(object).ensure_hash();
            return TaggedObject::from_tagged_impl(Smi::from_int(hash as i32).base);
        } else if is_oddball(instance_type) {
            let hash = cast::<Oddball, Self, _, Tagged<Oddball>>(object).to_string().ensure_hash();
            return TaggedObject::from_tagged_impl(Smi::from_int(hash as i32).base);
        } else if instance_type::is_bigint(instance_type) {
            let hash = cast::<BigInt, Self, _, Tagged<BigInt>>(object).hash();
            return TaggedObject::from_tagged_impl(Smi::from_int(hash as i32 & Smi::MAX_VALUE).base);
        } else if instance_type::is_shared_function_info(instance_type) {
            let hash = cast::<SharedFunctionInfo, Self, _, Tagged<SharedFunctionInfo>>(object).hash();
            return TaggedObject::from_tagged_impl(Smi::from_int(hash as i32 & Smi::MAX_VALUE).base);
        } else if is_scope_info(instance_type) {
            let hash = cast::<ScopeInfo, Self, _, Tagged<ScopeInfo>>(object).hash();
            return TaggedObject::from_tagged_impl(Smi::from_int(hash as i32 & Smi::MAX_VALUE).base);
        } else if is_script(instance_type) {
            let id = cast::<Script, Self, _, Tagged<Script>>(object).id();
            return TaggedObject::from_tagged_impl(Smi::from_int(smi_hash32(id as u32) as i32).base);
        } else if is_template_info(instance_type) {
            let hash = cast::<TemplateInfo, Self, _, Tagged<TemplateInfo>>(object).get_hash();
            rt::dcheck!(hash == (hash & SMI_HASH_MASK));
            return TaggedObject::from_tagged_impl(Smi::from_int(hash as i32).base);
        }
        rt::dcheck!(instance_type != instance_types::HOLE_TYPE);
        rt::dcheck!(is_js_receiver(object));
        object
    }

    /// Returns the permanent hash code associated with this object. May return
    /// undefined if not yet created.
    #[inline]
    pub unsafe fn get_hash(obj: TaggedObject) -> TaggedObject {
        let hash = Self::get_simple_hash(obj);
        if is_smi_object(hash) {
            return hash;
        }
        // Make sure that we never cast internal objects to JSReceivers.
        check!(is_js_receiver(obj), c"IsJSReceiver(obj)");
        let receiver = cast::<JSReceiver, Self, _, Tagged<JSReceiver>>(obj);
        receiver.get_identity_hash()
    }

    /// Returns an equivalent value that's safe to share across Isolates if
    /// possible. Acts as the identity function when value->is_shared().
    #[inline]
    pub unsafe fn share_heap_object(
        isolate: Ptr<Isolate>,
        value: Handle_2<HeapObject>,
        throw_if_cannot_be_shared: ShouldThrow,
    ) -> MaybeHandle<Self> {
        // Sharing values requires the RO space be shared.
        if is_shared(TaggedObject::from_tagged_impl(value.deref_heap_object().base)) {
            return MaybeHandle::from_handle(value);
        }
        Self::share_slow_handle(isolate, cast::<HeapObject, HeapObject, _, _>(value), throw_if_cannot_be_shared)
    }

    #[inline]
    pub unsafe fn share_object(
        isolate: Ptr<Isolate>,
        value: DirectHandle<Self, Handle<Self>>,
        throw_if_cannot_be_shared: ShouldThrow,
    ) -> MaybeDirectHandle<Self> {
        // Sharing values requires the RO space be shared.
        if is_shared(value.deref_object()) {
            return MaybeDirectHandle::from_direct_handle_2(value);
        }
        Self::share_slow_direct_handle(isolate, cast::<HeapObject, Self, _, _>(value), throw_if_cannot_be_shared)
    }

    /// Whether this Object can be held weakly, i.e. whether it can be used as a
    /// key in WeakMap, as a key in WeakSet, as the target of a WeakRef, or as a
    /// target or unregister token of a FinalizationRegistry.
    /// https://tc39.es/ecma262/#sec-canbeheldweakly
    #[inline]
    pub unsafe fn can_be_held_weakly(obj: TaggedObject) -> bool {
        if is_js_receiver(obj) {
            if V8_FLAGS.wasm_shared.to_value()
                && (is_wasm_struct(obj) || is_wasm_custom_map(obj) || is_wasm_array(obj))
                && HeapLayout::in_any_shared_space(cast::<HeapObject, Self, _, _>(obj))
            {
                return false;
            }
            return true;
        }
        is_symbol(obj) && !cast::<Symbol, Self, _, Tagged<Symbol>>(obj).is_in_public_symbol_table()
    }
}

impl Relocatable {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().vptr = Ptr::new(rt::table!(RELOCATABLE_VTABLE));
        self.m().isolate = isolate;
        self.m().prev = isolate.relocatable_top();
        isolate.set_relocatable_top(self.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(RELOCATABLE_VTABLE));
        rt::dcheck!(self.isolate.relocatable_top() == self.p());
        self.isolate.set_relocatable_top(self.prev);
    }
}

/// Predictably converts HeapObject or Address to uint32 by calculating
/// offset of the address in respective MemoryChunk.
#[inline]
pub unsafe fn object_address_for_hashing(object: usize) -> u32 { MemoryChunk::address_to_offset(object) }

#[inline]
pub unsafe fn make_entry_pair(
    isolate: Ptr<Isolate>,
    index: usize,
    value: DirectHandle<Object, Handle<Object>>,
) -> DirectHandle<Object, Handle<Object>> {
    let key = DirectHandle::<Object, Handle<Object>>::from_handle_string(isolate.factory().size_to_string(index, true));
    let entry_storage = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        2,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    entry_storage.set_value(0, key.deref_object(), WriteBarrierMode::SKIP_WRITE_BARRIER);
    entry_storage.set_value(1, value.deref_object(), WriteBarrierMode::SKIP_WRITE_BARRIER);
    DirectHandle::from_handle_js_array(isolate.factory().new_js_array_with_elements_u32(
        DirectHandle::from_direct_handle_fixed_array(entry_storage),
        ElementsKind::PACKED_ELEMENTS,
        2,
        AllocationType::Young,
    ))
}

#[inline]
pub unsafe fn make_entry_pair_object(
    isolate: Ptr<Isolate>,
    key: DirectHandle<Object, Handle<Object>>,
    value: DirectHandle<Object, Handle<Object>>,
) -> DirectHandle<Object, Handle<Object>> {
    let entry_storage = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        2,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    entry_storage.set_value(0, key.deref_object(), WriteBarrierMode::SKIP_WRITE_BARRIER);
    entry_storage.set_value(1, value.deref_object(), WriteBarrierMode::SKIP_WRITE_BARRIER);
    DirectHandle::from_handle_js_array(isolate.factory().new_js_array_with_elements_u32(
        DirectHandle::from_direct_handle_fixed_array(entry_storage),
        ElementsKind::PACKED_ELEMENTS,
        2,
        AllocationType::Young,
    ))
}

/// TODO(mythria): Move this to a better place.
pub unsafe fn get_should_throw(isolate: Ptr<Isolate>, should_throw: Maybe<ShouldThrow>) -> ShouldThrow {
    if should_throw.is_just() {
        return should_throw.from_just();
    }
    let mut mode = isolate.context().scope_info().language_mode();
    if matches!(mode, LanguageMode::Strict) {
        return ShouldThrow::ThrowOnError;
    }
    {
        rt::local!(it = StackFrameIterator::construct_with_thread_local_top(isolate, isolate.thread_local_top_mut()));
        'outer: while !it.done() {
            'next: {
                if !it.frame().is_javascript() {
                    break 'next;
                }
                // Get the language mode from closure.
                let js_frame = it.frame().cast::<JavaScriptFrame>();
                rt::scoped!(VectorSharedFunctionInfoTagged, functions = VectorSharedFunctionInfoTagged::new());
                js_frame.dyn_get_functions(functions.p());
                let closure_language_mode = functions.back_mut().language_mode();
                if closure_language_mode as u8 > mode as u8 {
                    mode = closure_language_mode;
                }
                break 'outer;
            }
            it.advance();
        }
    }
    if is_sloppy(mode) { ShouldThrow::DontThrow } else { ShouldThrow::ThrowOnError }
}

/// (Returns false whenever {result} is kUndefined.)
pub unsafe fn comparison_result_to_bool(op: Operation, result: ComparisonResult) -> bool {
    match op {
        Operation::LessThan => return matches!(result, ComparisonResult::LessThan),
        Operation::LessThanOrEqual => return matches!(result, ComparisonResult::LessThan | ComparisonResult::Equal),
        Operation::GreaterThan => return matches!(result, ComparisonResult::GreaterThan),
        Operation::GreaterThanOrEqual => {
            return matches!(result, ComparisonResult::GreaterThan | ComparisonResult::Equal);
        }
        _ => {}
    }
    unreachable!()
}

pub unsafe fn to_string(ret: Ptr<string>, instance_type: InstanceType) {
    if is_js_api_object(instance_type) {
        rt::object!(ss = stringstream::construct());
        print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"[api object] ".p())
            .shl_i32(instance_type as i16 as i32 - crate::instance_types::api::kFirstJSApiObjectType);
        ss.str(ret);
        return;
    }
    match instance_type {
        instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(c"INTERNALIZED_TWO_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE => {
            *ret.m() =
                string::with_value(c"EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(c"INTERNALIZED_ONE_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => {
            *ret.m() =
                string::with_value(c"EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(
                c"UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".p(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(
                c"UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".p(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SEQ_TWO_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(c"SEQ_TWO_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CONS_TWO_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(c"CONS_TWO_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(c"EXTERNAL_TWO_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SLICED_TWO_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(c"SLICED_TWO_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::THIN_TWO_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(c"THIN_TWO_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SEQ_ONE_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(c"SEQ_ONE_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CONS_ONE_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(c"CONS_ONE_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(c"EXTERNAL_ONE_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SLICED_ONE_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(c"SLICED_ONE_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::THIN_ONE_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(c"THIN_ONE_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(c"UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(c"UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(c"SHARED_SEQ_TWO_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(c"SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(c"SHARED_SEQ_ONE_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
            *ret.m() = string::with_value(c"SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
            *ret.m() =
                string::with_value(c"SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
            *ret.m() =
                string::with_value(c"SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SYMBOL_TYPE => {
            *ret.m() = string::with_value(c"SYMBOL_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::BIG_INT_BASE_TYPE => {
            *ret.m() = string::with_value(c"BIG_INT_BASE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::HEAP_NUMBER_TYPE => {
            *ret.m() = string::with_value(c"HEAP_NUMBER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ODDBALL_TYPE => {
            *ret.m() = string::with_value(c"ODDBALL_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE => {
            *ret.m() = string::with_value(c"PROMISE_FULFILL_REACTION_JOB_TASK_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE => {
            *ret.m() = string::with_value(c"PROMISE_REJECT_REACTION_JOB_TASK_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ASYNC_RESUME_TASK_TYPE => {
            *ret.m() = string::with_value(c"ASYNC_RESUME_TASK_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CALLABLE_TASK_TYPE => {
            *ret.m() = string::with_value(c"CALLABLE_TASK_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CALLBACK_TASK_TYPE => {
            *ret.m() = string::with_value(c"CALLBACK_TASK_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE => {
            *ret.m() = string::with_value(c"PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::LOAD_HANDLER_TYPE => {
            *ret.m() = string::with_value(c"LOAD_HANDLER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::STORE_HANDLER_TYPE => {
            *ret.m() = string::with_value(c"STORE_HANDLER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ACCESS_CHECK_INFO_TYPE => {
            *ret.m() = string::with_value(c"ACCESS_CHECK_INFO_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ACCESSOR_PAIR_TYPE => {
            *ret.m() = string::with_value(c"ACCESSOR_PAIR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE => {
            *ret.m() = string::with_value(c"ALIASED_ARGUMENTS_ENTRY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE => {
            *ret.m() = string::with_value(c"ARRAY_BOILERPLATE_DESCRIPTION_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ASYNC_GENERATOR_REQUEST_TYPE => {
            *ret.m() = string::with_value(c"ASYNC_GENERATOR_REQUEST_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::BREAK_POINT_TYPE => {
            *ret.m() = string::with_value(c"BREAK_POINT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::BREAK_POINT_INFO_TYPE => {
            *ret.m() = string::with_value(c"BREAK_POINT_INFO_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::BYTECODE_WRAPPER_TYPE => {
            *ret.m() = string::with_value(c"BYTECODE_WRAPPER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CALL_SITE_INFO_TYPE => {
            *ret.m() = string::with_value(c"CALL_SITE_INFO_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CLASS_BOILERPLATE_TYPE => {
            *ret.m() = string::with_value(c"CLASS_BOILERPLATE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CLASS_POSITIONS_TYPE => {
            *ret.m() = string::with_value(c"CLASS_POSITIONS_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CODE_WRAPPER_TYPE => {
            *ret.m() = string::with_value(c"CODE_WRAPPER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE => {
            *ret.m() = string::with_value(c"DEBUG_SCRIPT_SCOPE_INFO_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ENUM_CACHE_TYPE => {
            *ret.m() = string::with_value(c"ENUM_CACHE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ERROR_STACK_DATA_TYPE => {
            *ret.m() = string::with_value(c"ERROR_STACK_DATA_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FEEDBACK_CELL_TYPE => {
            *ret.m() = string::with_value(c"FEEDBACK_CELL_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE => {
            *ret.m() = string::with_value(c"FOR_IN_ENUMERATOR_HOLDER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE => {
            *ret.m() = string::with_value(c"FUNCTION_TEMPLATE_RARE_DATA_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::MODULE_REQUEST_TYPE => {
            *ret.m() = string::with_value(c"MODULE_REQUEST_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROMISE_CAPABILITY_TYPE => {
            *ret.m() = string::with_value(c"PROMISE_CAPABILITY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROMISE_REACTION_TYPE => {
            *ret.m() = string::with_value(c"PROMISE_REACTION_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"PROPERTY_DESCRIPTOR_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROTOTYPE_INFO_TYPE => {
            *ret.m() = string::with_value(c"PROTOTYPE_INFO_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE => {
            *ret.m() = string::with_value(c"PROTOTYPE_SHARED_CLOSURE_INFO_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE => {
            *ret.m() = string::with_value(c"REG_EXP_BOILERPLATE_DESCRIPTION_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::REG_EXP_DATA_WRAPPER_TYPE => {
            *ret.m() = string::with_value(c"REG_EXP_DATA_WRAPPER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SCRIPT_TYPE => {
            *ret.m() = string::with_value(c"SCRIPT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SCRIPT_OR_MODULE_TYPE => {
            *ret.m() = string::with_value(c"SCRIPT_OR_MODULE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE => {
            *ret.m() = string::with_value(c"SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::STACK_FRAME_INFO_TYPE => {
            *ret.m() = string::with_value(c"STACK_FRAME_INFO_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::STACK_TRACE_INFO_TYPE => {
            *ret.m() = string::with_value(c"STACK_TRACE_INFO_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE => {
            *ret.m() = string::with_value(c"TEMPLATE_OBJECT_DESCRIPTION_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TUPLE2_TYPE => {
            *ret.m() = string::with_value(c"TUPLE2_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_EXCEPTION_TAG_TYPE => {
            *ret.m() = string::with_value(c"WASM_EXCEPTION_TAG_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE => {
            *ret.m() = string::with_value(c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE => {
            *ret.m() =
                string::with_value(c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE => {
            *ret.m() =
                string::with_value(c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE => {
            *ret.m() = string::with_value(
                c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE".p(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::REG_EXP_DATA_TYPE => {
            *ret.m() = string::with_value(c"REG_EXP_DATA_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ATOM_REG_EXP_DATA_TYPE => {
            *ret.m() = string::with_value(c"ATOM_REG_EXP_DATA_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::IR_REG_EXP_DATA_TYPE => {
            *ret.m() = string::with_value(c"IR_REG_EXP_DATA_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_FUNCTION_DATA_TYPE => {
            *ret.m() = string::with_value(c"WASM_FUNCTION_DATA_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_CAPI_FUNCTION_DATA_TYPE => {
            *ret.m() = string::with_value(c"WASM_CAPI_FUNCTION_DATA_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE => {
            *ret.m() = string::with_value(c"WASM_EXPORTED_FUNCTION_DATA_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::BYTECODE_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"BYTECODE_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CODE_TYPE => {
            *ret.m() = string::with_value(c"CODE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::DEBUG_INFO_TYPE => {
            *ret.m() = string::with_value(c"DEBUG_INFO_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::INTERPRETER_DATA_TYPE => {
            *ret.m() = string::with_value(c"INTERPRETER_DATA_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_DISPATCH_TABLE_TYPE => {
            *ret.m() = string::with_value(c"WASM_DISPATCH_TABLE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_INTERNAL_FUNCTION_TYPE => {
            *ret.m() = string::with_value(c"WASM_INTERNAL_FUNCTION_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_SUSPENDER_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"WASM_SUSPENDER_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE => {
            *ret.m() = string::with_value(c"WASM_TRUSTED_INSTANCE_DATA_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROTECTED_FIXED_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"PROTECTED_FIXED_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"PROTECTED_WEAK_FIXED_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TRUSTED_BYTE_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"TRUSTED_BYTE_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TRUSTED_FIXED_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"TRUSTED_FIXED_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"TRUSTED_WEAK_FIXED_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::INSTRUCTION_STREAM_TYPE => {
            *ret.m() = string::with_value(c"INSTRUCTION_STREAM_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE => {
            *ret.m() = string::with_value(c"SHARED_FUNCTION_INFO_WRAPPER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TRUSTED_FOREIGN_TYPE => {
            *ret.m() = string::with_value(c"TRUSTED_FOREIGN_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE => {
            *ret.m() = string::with_value(c"WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_IMPORT_DATA_TYPE => {
            *ret.m() = string::with_value(c"WASM_IMPORT_DATA_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::MAP_TYPE => {
            *ret.m() = string::with_value(c"MAP_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_CUSTOM_MAP_TYPE => {
            *ret.m() = string::with_value(c"WASM_CUSTOM_MAP_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FOREIGN_TYPE => {
            *ret.m() = string::with_value(c"FOREIGN_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FIXED_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"FIXED_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::HASH_TABLE_TYPE => {
            *ret.m() = string::with_value(c"HASH_TABLE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::EPHEMERON_HASH_TABLE_TYPE => {
            *ret.m() = string::with_value(c"EPHEMERON_HASH_TABLE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::GLOBAL_DICTIONARY_TYPE => {
            *ret.m() = string::with_value(c"GLOBAL_DICTIONARY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::NAME_DICTIONARY_TYPE => {
            *ret.m() = string::with_value(c"NAME_DICTIONARY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE => {
            *ret.m() = string::with_value(c"NAME_TO_INDEX_HASH_TABLE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::NUMBER_DICTIONARY_TYPE => {
            *ret.m() = string::with_value(c"NUMBER_DICTIONARY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::REGISTERED_SYMBOL_TABLE_TYPE => {
            *ret.m() = string::with_value(c"REGISTERED_SYMBOL_TABLE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SIMPLE_NAME_DICTIONARY_TYPE => {
            *ret.m() = string::with_value(c"SIMPLE_NAME_DICTIONARY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE => {
            *ret.m() = string::with_value(c"SIMPLE_NUMBER_DICTIONARY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ORDERED_HASH_MAP_TYPE => {
            *ret.m() = string::with_value(c"ORDERED_HASH_MAP_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ORDERED_HASH_SET_TYPE => {
            *ret.m() = string::with_value(c"ORDERED_HASH_SET_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ORDERED_NAME_DICTIONARY_TYPE => {
            *ret.m() = string::with_value(c"ORDERED_NAME_DICTIONARY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WEAK_FIXED_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"WEAK_FIXED_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TRANSITION_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"TRANSITION_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::BYTE_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"BYTE_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"CLOSURE_FEEDBACK_CELL_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FIXED_DOUBLE_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"FIXED_DOUBLE_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE => {
            *ret.m() = string::with_value(c"OBJECT_BOILERPLATE_DESCRIPTION_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::REG_EXP_MATCH_INFO_TYPE => {
            *ret.m() = string::with_value(c"REG_EXP_MATCH_INFO_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE => {
            *ret.m() = string::with_value(c"SLOPPY_ARGUMENTS_ELEMENTS_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::AWAIT_CONTEXT_TYPE => {
            *ret.m() = string::with_value(c"AWAIT_CONTEXT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::BLOCK_CONTEXT_TYPE => {
            *ret.m() = string::with_value(c"BLOCK_CONTEXT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CATCH_CONTEXT_TYPE => {
            *ret.m() = string::with_value(c"CATCH_CONTEXT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::DEBUG_EVALUATE_CONTEXT_TYPE => {
            *ret.m() = string::with_value(c"DEBUG_EVALUATE_CONTEXT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::EVAL_CONTEXT_TYPE => {
            *ret.m() = string::with_value(c"EVAL_CONTEXT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FUNCTION_CONTEXT_TYPE => {
            *ret.m() = string::with_value(c"FUNCTION_CONTEXT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::MODULE_CONTEXT_TYPE => {
            *ret.m() = string::with_value(c"MODULE_CONTEXT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::NATIVE_CONTEXT_TYPE => {
            *ret.m() = string::with_value(c"NATIVE_CONTEXT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SCRIPT_CONTEXT_TYPE => {
            *ret.m() = string::with_value(c"SCRIPT_CONTEXT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WITH_CONTEXT_TYPE => {
            *ret.m() = string::with_value(c"WITH_CONTEXT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE => {
            *ret.m() = string::with_value(c"TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE => {
            *ret.m() = string::with_value(c"TURBOSHAFT_FLOAT64_SET_TYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE => {
            *ret.m() = string::with_value(c"TURBOSHAFT_WORD32_RANGE_TYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE => {
            *ret.m() = string::with_value(c"TURBOSHAFT_WORD32_SET_TYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE => {
            *ret.m() = string::with_value(c"TURBOSHAFT_WORD64_RANGE_TYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE => {
            *ret.m() = string::with_value(c"TURBOSHAFT_WORD64_SET_TYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TURBOFAN_BITSET_TYPE_TYPE => {
            *ret.m() = string::with_value(c"TURBOFAN_BITSET_TYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE => {
            *ret.m() = string::with_value(c"TURBOFAN_HEAP_CONSTANT_TYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE => {
            *ret.m() = string::with_value(c"TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TURBOFAN_RANGE_TYPE_TYPE => {
            *ret.m() = string::with_value(c"TURBOFAN_RANGE_TYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TURBOFAN_UNION_TYPE_TYPE => {
            *ret.m() = string::with_value(c"TURBOFAN_UNION_TYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SMALL_ORDERED_HASH_MAP_TYPE => {
            *ret.m() = string::with_value(c"SMALL_ORDERED_HASH_MAP_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SMALL_ORDERED_HASH_SET_TYPE => {
            *ret.m() = string::with_value(c"SMALL_ORDERED_HASH_SET_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE => {
            *ret.m() = string::with_value(c"SMALL_ORDERED_NAME_DICTIONARY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FUNCTION_TEMPLATE_INFO_TYPE => {
            *ret.m() = string::with_value(c"FUNCTION_TEMPLATE_INFO_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::OBJECT_TEMPLATE_INFO_TYPE => {
            *ret.m() = string::with_value(c"OBJECT_TEMPLATE_INFO_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::DICTIONARY_TEMPLATE_INFO_TYPE => {
            *ret.m() = string::with_value(c"DICTIONARY_TEMPLATE_INFO_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SOURCE_TEXT_MODULE_TYPE => {
            *ret.m() = string::with_value(c"SOURCE_TEXT_MODULE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SYNTHETIC_MODULE_TYPE => {
            *ret.m() = string::with_value(c"SYNTHETIC_MODULE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ACCESSOR_INFO_TYPE => {
            *ret.m() = string::with_value(c"ACCESSOR_INFO_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ALLOCATION_SITE_TYPE => {
            *ret.m() = string::with_value(c"ALLOCATION_SITE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ARRAY_LIST_TYPE => {
            *ret.m() = string::with_value(c"ARRAY_LIST_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CELL_TYPE => {
            *ret.m() = string::with_value(c"CELL_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CONTEXT_CELL_TYPE => {
            *ret.m() = string::with_value(c"CONTEXT_CELL_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::COVERAGE_INFO_TYPE => {
            *ret.m() = string::with_value(c"COVERAGE_INFO_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CPP_GCMANAGED_BASE_TYPE => {
            *ret.m() = string::with_value(c"CPP_GCMANAGED_BASE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"CPP_HEAP_EXTERNAL_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::DESCRIPTOR_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"DESCRIPTOR_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::DOUBLE_STRING_CACHE_TYPE => {
            *ret.m() = string::with_value(c"DOUBLE_STRING_CACHE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::EMBEDDER_DATA_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"EMBEDDER_DATA_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FEEDBACK_METADATA_TYPE => {
            *ret.m() = string::with_value(c"FEEDBACK_METADATA_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FEEDBACK_VECTOR_TYPE => {
            *ret.m() = string::with_value(c"FEEDBACK_VECTOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FILLER_TYPE => {
            *ret.m() = string::with_value(c"FILLER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FREE_SPACE_TYPE => {
            *ret.m() = string::with_value(c"FREE_SPACE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::HASH_SEED_WRAPPER_TYPE => {
            *ret.m() = string::with_value(c"HASH_SEED_WRAPPER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::HOLE_TYPE => {
            *ret.m() = string::with_value(c"HOLE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::INTERCEPTOR_INFO_TYPE => {
            *ret.m() = string::with_value(c"INTERCEPTOR_INFO_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::MEGA_DOM_HANDLER_TYPE => {
            *ret.m() = string::with_value(c"MEGA_DOM_HANDLER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE => {
            *ret.m() = string::with_value(c"ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PREPARSE_DATA_TYPE => {
            *ret.m() = string::with_value(c"PREPARSE_DATA_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROPERTY_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"PROPERTY_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROPERTY_CELL_TYPE => {
            *ret.m() = string::with_value(c"PROPERTY_CELL_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SCOPE_INFO_TYPE => {
            *ret.m() = string::with_value(c"SCOPE_INFO_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SCRIPT_CONTEXT_TABLE_TYPE => {
            *ret.m() = string::with_value(c"SCRIPT_CONTEXT_TABLE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SHARED_FUNCTION_INFO_TYPE => {
            *ret.m() = string::with_value(c"SHARED_FUNCTION_INFO_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SORT_STATE_TYPE => {
            *ret.m() = string::with_value(c"SORT_STATE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SWISS_NAME_DICTIONARY_TYPE => {
            *ret.m() = string::with_value(c"SWISS_NAME_DICTIONARY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => {
            *ret.m() = string::with_value(c"UNINITIALIZED_HEAP_NUMBER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_CONTINUATION_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"WASM_CONTINUATION_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_FAST_API_CALL_DATA_TYPE => {
            *ret.m() = string::with_value(c"WASM_FAST_API_CALL_DATA_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_FUNC_REF_TYPE => {
            *ret.m() = string::with_value(c"WASM_FUNC_REF_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_NULL_TYPE => {
            *ret.m() = string::with_value(c"WASM_NULL_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_RESUME_DATA_TYPE => {
            *ret.m() = string::with_value(c"WASM_RESUME_DATA_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_STACK_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"WASM_STACK_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_STRING_VIEW_ITER_TYPE => {
            *ret.m() = string::with_value(c"WASM_STRING_VIEW_ITER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_TYPE_INFO_TYPE => {
            *ret.m() = string::with_value(c"WASM_TYPE_INFO_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WEAK_ARRAY_LIST_TYPE => {
            *ret.m() = string::with_value(c"WEAK_ARRAY_LIST_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WEAK_CELL_TYPE => {
            *ret.m() = string::with_value(c"WEAK_CELL_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"WASM_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_STRUCT_TYPE => {
            *ret.m() = string::with_value(c"WASM_STRUCT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_PROXY_TYPE => {
            *ret.m() = string::with_value(c"JS_PROXY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"JS_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_MODULE_NAMESPACE_TYPE => {
            *ret.m() = string::with_value(c"JS_MODULE_NAMESPACE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE => {
            *ret.m() = string::with_value(c"JS_DEFERRED_MODULE_NAMESPACE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_GLOBAL_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"JS_GLOBAL_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_GLOBAL_PROXY_TYPE => {
            *ret.m() = string::with_value(c"JS_GLOBAL_PROXY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_SPECIAL_API_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"JS_SPECIAL_API_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_PRIMITIVE_WRAPPER_TYPE => {
            *ret.m() = string::with_value(c"JS_PRIMITIVE_WRAPPER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_API_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"JS_API_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"JS_LAST_DUMMY_API_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_DATA_VIEW_TYPE => {
            *ret.m() = string::with_value(c"JS_DATA_VIEW_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE => {
            *ret.m() = string::with_value(c"JS_RAB_GSAB_DATA_VIEW_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_TYPED_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"JS_TYPED_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_DETACHED_TYPED_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"JS_DETACHED_TYPED_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ARRAY_BUFFER_TYPE => {
            *ret.m() = string::with_value(c"JS_ARRAY_BUFFER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE => {
            *ret.m() = string::with_value(c"JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE => {
            *ret.m() = string::with_value(c"JS_FUNCTION_WITH_PROTOTYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            *ret.m() = string::with_value(c"BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            *ret.m() = string::with_value(c"BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            *ret.m() = string::with_value(c"FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            *ret.m() = string::with_value(c"FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            *ret.m() = string::with_value(c"FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            *ret.m() = string::with_value(c"INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            *ret.m() = string::with_value(c"INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            *ret.m() = string::with_value(c"INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            *ret.m() = string::with_value(c"UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            *ret.m() = string::with_value(c"UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            *ret.m() =
                string::with_value(c"UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            *ret.m() = string::with_value(c"UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ARRAY_CONSTRUCTOR_TYPE => {
            *ret.m() = string::with_value(c"JS_ARRAY_CONSTRUCTOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_PROMISE_CONSTRUCTOR_TYPE => {
            *ret.m() = string::with_value(c"JS_PROMISE_CONSTRUCTOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE => {
            *ret.m() = string::with_value(c"JS_REG_EXP_CONSTRUCTOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_CLASS_CONSTRUCTOR_TYPE => {
            *ret.m() = string::with_value(c"JS_CLASS_CONSTRUCTOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_BOUND_FUNCTION_TYPE => {
            *ret.m() = string::with_value(c"JS_BOUND_FUNCTION_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_WRAPPED_FUNCTION_TYPE => {
            *ret.m() = string::with_value(c"JS_WRAPPED_FUNCTION_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE => {
            *ret.m() = string::with_value(c"JS_ARRAY_ITERATOR_PROTOTYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ITERATOR_PROTOTYPE_TYPE => {
            *ret.m() = string::with_value(c"JS_ITERATOR_PROTOTYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE => {
            *ret.m() = string::with_value(c"JS_MAP_ITERATOR_PROTOTYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_OBJECT_PROTOTYPE_TYPE => {
            *ret.m() = string::with_value(c"JS_OBJECT_PROTOTYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_PROMISE_PROTOTYPE_TYPE => {
            *ret.m() = string::with_value(c"JS_PROMISE_PROTOTYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_REG_EXP_PROTOTYPE_TYPE => {
            *ret.m() = string::with_value(c"JS_REG_EXP_PROTOTYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE => {
            *ret.m() = string::with_value(c"JS_SET_ITERATOR_PROTOTYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_SET_PROTOTYPE_TYPE => {
            *ret.m() = string::with_value(c"JS_SET_PROTOTYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE => {
            *ret.m() = string::with_value(c"JS_STRING_ITERATOR_PROTOTYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE => {
            *ret.m() = string::with_value(c"JS_TYPED_ARRAY_PROTOTYPE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE => {
            *ret.m() = string::with_value(c"JS_ITERATOR_CONCAT_HELPER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ITERATOR_DROP_HELPER_TYPE => {
            *ret.m() = string::with_value(c"JS_ITERATOR_DROP_HELPER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ITERATOR_FILTER_HELPER_TYPE => {
            *ret.m() = string::with_value(c"JS_ITERATOR_FILTER_HELPER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE => {
            *ret.m() = string::with_value(c"JS_ITERATOR_FLAT_MAP_HELPER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ITERATOR_MAP_HELPER_TYPE => {
            *ret.m() = string::with_value(c"JS_ITERATOR_MAP_HELPER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ITERATOR_TAKE_HELPER_TYPE => {
            *ret.m() = string::with_value(c"JS_ITERATOR_TAKE_HELPER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ITERATOR_ZIP_HELPER_TYPE => {
            *ret.m() = string::with_value(c"JS_ITERATOR_ZIP_HELPER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE => {
            *ret.m() = string::with_value(c"JS_ITERATOR_ZIP_KEYED_HELPER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_MAP_KEY_ITERATOR_TYPE => {
            *ret.m() = string::with_value(c"JS_MAP_KEY_ITERATOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE => {
            *ret.m() = string::with_value(c"JS_MAP_KEY_VALUE_ITERATOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_MAP_VALUE_ITERATOR_TYPE => {
            *ret.m() = string::with_value(c"JS_MAP_VALUE_ITERATOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE => {
            *ret.m() = string::with_value(c"JS_SET_KEY_VALUE_ITERATOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_SET_VALUE_ITERATOR_TYPE => {
            *ret.m() = string::with_value(c"JS_SET_VALUE_ITERATOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_DISPOSABLE_STACK_BASE_TYPE => {
            *ret.m() = string::with_value(c"JS_DISPOSABLE_STACK_BASE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE => {
            *ret.m() = string::with_value(c"JS_ASYNC_DISPOSABLE_STACK_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE => {
            *ret.m() = string::with_value(c"JS_SYNC_DISPOSABLE_STACK_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_GENERATOR_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"JS_GENERATOR_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"JS_ASYNC_FUNCTION_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"JS_ASYNC_GENERATOR_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_MAP_TYPE => {
            *ret.m() = string::with_value(c"JS_MAP_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_SET_TYPE => {
            *ret.m() = string::with_value(c"JS_SET_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE => {
            *ret.m() = string::with_value(c"JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_PROMISE_TYPE => {
            *ret.m() = string::with_value(c"JS_PROMISE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_WEAK_MAP_TYPE => {
            *ret.m() = string::with_value(c"JS_WEAK_MAP_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_WEAK_SET_TYPE => {
            *ret.m() = string::with_value(c"JS_WEAK_SET_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ARGUMENTS_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"JS_ARGUMENTS_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ARRAY_TYPE => {
            *ret.m() = string::with_value(c"JS_ARRAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ARRAY_ITERATOR_TYPE => {
            *ret.m() = string::with_value(c"JS_ARRAY_ITERATOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE => {
            *ret.m() = string::with_value(c"JS_ASYNC_FROM_SYNC_ITERATOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_COLLATOR_TYPE => {
            *ret.m() = string::with_value(c"JS_COLLATOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"JS_CONTEXT_EXTENSION_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_DATE_TYPE => {
            *ret.m() = string::with_value(c"JS_DATE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_DATE_TIME_FORMAT_TYPE => {
            *ret.m() = string::with_value(c"JS_DATE_TIME_FORMAT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_DISPLAY_NAMES_TYPE => {
            *ret.m() = string::with_value(c"JS_DISPLAY_NAMES_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_DURATION_FORMAT_TYPE => {
            *ret.m() = string::with_value(c"JS_DURATION_FORMAT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ERROR_TYPE => {
            *ret.m() = string::with_value(c"JS_ERROR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_EXTERNAL_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"JS_EXTERNAL_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_FINALIZATION_REGISTRY_TYPE => {
            *ret.m() = string::with_value(c"JS_FINALIZATION_REGISTRY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_LIST_FORMAT_TYPE => {
            *ret.m() = string::with_value(c"JS_LIST_FORMAT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_LOCALE_TYPE => {
            *ret.m() = string::with_value(c"JS_LOCALE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_MESSAGE_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"JS_MESSAGE_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_NUMBER_FORMAT_TYPE => {
            *ret.m() = string::with_value(c"JS_NUMBER_FORMAT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_PLURAL_RULES_TYPE => {
            *ret.m() = string::with_value(c"JS_PLURAL_RULES_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_RAW_JSON_TYPE => {
            *ret.m() = string::with_value(c"JS_RAW_JSON_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_REG_EXP_TYPE => {
            *ret.m() = string::with_value(c"JS_REG_EXP_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE => {
            *ret.m() = string::with_value(c"JS_REG_EXP_STRING_ITERATOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_RELATIVE_TIME_FORMAT_TYPE => {
            *ret.m() = string::with_value(c"JS_RELATIVE_TIME_FORMAT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_SEGMENT_ITERATOR_TYPE => {
            *ret.m() = string::with_value(c"JS_SEGMENT_ITERATOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_SEGMENTER_TYPE => {
            *ret.m() = string::with_value(c"JS_SEGMENTER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_SEGMENTS_TYPE => {
            *ret.m() = string::with_value(c"JS_SEGMENTS_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_SHADOW_REALM_TYPE => {
            *ret.m() = string::with_value(c"JS_SHADOW_REALM_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_STRING_ITERATOR_TYPE => {
            *ret.m() = string::with_value(c"JS_STRING_ITERATOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_TEMPORAL_DURATION_TYPE => {
            *ret.m() = string::with_value(c"JS_TEMPORAL_DURATION_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_TEMPORAL_INSTANT_TYPE => {
            *ret.m() = string::with_value(c"JS_TEMPORAL_INSTANT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE => {
            *ret.m() = string::with_value(c"JS_TEMPORAL_PLAIN_DATE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE => {
            *ret.m() = string::with_value(c"JS_TEMPORAL_PLAIN_DATE_TIME_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE => {
            *ret.m() = string::with_value(c"JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE => {
            *ret.m() = string::with_value(c"JS_TEMPORAL_PLAIN_TIME_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE => {
            *ret.m() = string::with_value(c"JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE => {
            *ret.m() = string::with_value(c"JS_TEMPORAL_ZONED_DATE_TIME_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_V8_BREAK_ITERATOR_TYPE => {
            *ret.m() = string::with_value(c"JS_V8_BREAK_ITERATOR_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE => {
            *ret.m() = string::with_value(c"JS_VALID_ITERATOR_WRAPPER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_WEAK_REF_TYPE => {
            *ret.m() = string::with_value(c"JS_WEAK_REF_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE => {
            *ret.m() = string::with_value(c"WASM_CUSTOM_MAP_WRAPPER_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_EXCEPTION_PACKAGE_TYPE => {
            *ret.m() = string::with_value(c"WASM_EXCEPTION_PACKAGE_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_GLOBAL_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"WASM_GLOBAL_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_INSTANCE_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"WASM_INSTANCE_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_MEMORY_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"WASM_MEMORY_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_MODULE_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"WASM_MODULE_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_SUSPENDING_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"WASM_SUSPENDING_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_TABLE_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"WASM_TABLE_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_TAG_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"WASM_TAG_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_VALUE_OBJECT_TYPE => {
            *ret.m() = string::with_value(c"WASM_VALUE_OBJECT_TYPE".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        _ => {}
    }
    rt::object!(ss = stringstream::construct());
    print_str(
        print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"[unknown instance type ".p())
            .shl_i16(instance_type as i16),
        c"]".p(),
    );
    ss.str(ret);
}

pub unsafe fn print_instance_type(os: Ptr<ostream>, instance_type: InstanceType) -> Ptr<ostream> {
    rt::object!(string, t = to_string(instance_type));
    print_string(os, t)
}

rt::forward!(Ptr<ostream> as OpShl<InstanceType>: op_shl(os: Self, instance_type: InstanceType) -> Self = print_instance_type);

pub unsafe fn print_property_cell_type(os: Ptr<ostream>, type_: PropertyCellType) -> Ptr<ostream> {
    match type_ {
        PropertyCellType::Undefined => print_str(os, c"Undefined".p()),
        PropertyCellType::Constant => print_str(os, c"Constant".p()),
        PropertyCellType::ConstantType => print_str(os, c"ConstantType".p()),
        PropertyCellType::Mutable => print_str(os, c"Mutable".p()),
        PropertyCellType::InTransition => print_str(os, c"InTransition".p()),
    }
}

pub unsafe fn print_private_symbol_kind(os: Ptr<ostream>, kind: PrivateSymbolKind) -> Ptr<ostream> {
    match kind {
        PrivateSymbolKind::Public => print_str(os, c"Public".p()),
        PrivateSymbolKind::Internal => print_str(os, c"Internal".p()),
        PrivateSymbolKind::FieldName => print_str(os, c"FieldName".p()),
        PrivateSymbolKind::Brand => print_str(os, c"Brand".p()),
    }
}

impl Object {
    pub unsafe fn optimal_type(
        obj: TaggedObject,
        isolate: Ptr<Isolate>,
        representation: Representation,
    ) -> DirectHandle<FieldType> {
        if representation.is_none() {
            return FieldType::none_with_isolate(isolate);
        }
        if V8_FLAGS.track_field_types.to_value() {
            if representation.is_heap_object() && is_heap_object(obj) {
                // We can track only JavaScript objects with stable maps.
                let map =
                    <DirectHandle<Map>>::with_object(cast::<HeapObject, Self, _, TaggedHeapObject>(obj).map(), isolate);
                if map.is_stable() && is_js_receiver_map(map.deref()) {
                    return FieldType::class_direct_handle(map, isolate);
                }
            }
        }
        FieldType::any_with_isolate(isolate)
    }

    pub unsafe fn new_storage_for(
        isolate: Ptr<Isolate>,
        object: Handle<UnionStringHoleUninitializedHeapNumber>,
        representation: Representation,
    ) -> Handle<UnionStringHoleUninitializedHeapNumber> {
        if !representation.is_double() {
            return object;
        }
        // DCHECK(!IsUninitializedHeapNumber(*object));
        if is_uninitialized_heap_number(object.deref().base) {
            return object;
        }
        if is_uninitialized_hole_object(object.deref().base) {
            return Handle::from_handle(isolate.factory().new_uninitialized_heap_number());
        }
        let result = isolate.factory().new_heap_number_from_bits::<{ AllocationType::Young as u8 }, Isolate>(0);
        if is_heap_number(object.deref().base) {
            // Ensure that all bits of the double value are preserved.
            result.set_value_as_bits(
                cast::<HeapNumber, UnionStringHoleUninitializedHeapNumber, _, Tagged<HeapNumber>>(object.deref())
                    .value_as_bits(),
            );
        } else {
            result.set_value(
                cast::<Smi, UnionStringHoleUninitializedHeapNumber, _, TaggedSmi>(object.deref()).value() as f64
            );
        }
        Handle::from_handle(result)
    }

    pub unsafe fn wrap_for_read_old(
        isolate: Ptr<LocalIsolate>,
        object: Handle<JSAny>,
        representation: Representation,
    ) -> Handle<JSAny> {
        // DCHECK(!is_uninitialized_hole(*object));
        if !representation.is_double() {
            // DCHECK(Object::fits_representation(*object, representation));
            return object;
        }
        Handle::from_handle(isolate.factory().new_heap_number_from_bits::<{ AllocationType::Old as u8 }, LocalIsolate>(
            cast::<HeapNumber, JSAny, _, Tagged<HeapNumber>>(object.deref()).value_as_bits(),
        ))
    }

    pub unsafe fn wrap_for_read_young(
        isolate: Ptr<Isolate>,
        object: Handle<JSAny>,
        representation: Representation,
    ) -> Handle<JSAny> {
        // DCHECK(!is_uninitialized_hole(*object));
        if !representation.is_double() {
            // DCHECK(Object::fits_representation(*object, representation));
            return object;
        }
        Handle::from_handle(isolate.factory().new_heap_number_from_bits::<{ AllocationType::Young as u8 }, Isolate>(
            cast::<HeapNumber, JSAny, _, Tagged<HeapNumber>>(object.deref()).value_as_bits(),
        ))
    }

    pub unsafe fn to_object_impl(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self, Handle<Self>>,
        method_name: Ptr<i8>,
    ) -> MaybeHandle<JSReceiver> {
        rt::dcheck!(!is_js_receiver(object.deref_object())); // Use ToObject() for fast path.
        let native_context = <DirectHandle<Context>>::from_handle_native_context(isolate.native_context());
        let constructor: DirectHandle<JSFunction> = if is_smi_object(object.deref_object()) {
            direct_handle_tagged::<JSFunction, _, Handle_2<JSFunction>>(native_context.number_function(), isolate)
        } else {
            let constructor_function_index =
                cast::<HeapObject, Self, _, DirectHandle<HeapObject>>(object).map().get_constructor_function_index();
            if constructor_function_index == Map::NO_CONSTRUCTOR_FUNCTION_INDEX {
                if !method_name.is_null() {
                    throw_new_error_4!(
                        isolate,
                        new_type_error_with_args_string_handle(
                            MessageTemplate::CalledOnNullOrUndefined,
                            isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
                        )
                    );
                }
                throw_new_error_2!(isolate, new_type_error(MessageTemplate::UndefinedOrNullToObject));
            }
            direct_handle_tagged::<JSFunction, _, Handle_2<JSFunction>>(
                cast::<JSFunction, Self, _, Tagged<JSFunction>>(native_context.get_no_cell(constructor_function_index)),
                isolate,
            )
        };
        let result = isolate.factory().new_js_object(
            constructor,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        cast::<JSPrimitiveWrapper, JSObject, _, Handle_2<JSPrimitiveWrapper>>(result)
            .set_value(cast::<JSAny, Self, _, _>(object.deref_object()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        MaybeHandle::from_handle(result)
    }

    /// ES6 section 9.2.1.2, OrdinaryCallBindThis for sloppy callee.
    pub unsafe fn convert_receiver(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeDirectHandle<JSReceiver> {
        if is_js_receiver(object.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(cast::<JSReceiver, Self, _, DirectHandle<JSReceiver>>(
                object,
            ));
        }
        if is_null_or_undefined(object.deref_object()) {
            return MaybeDirectHandle::from_handle::<JSGlobalProxy, _>(isolate.global_proxy());
        }
        Self::to_object_object_direct_handle(isolate, object, Ptr::null())
    }

    pub unsafe fn convert_to_number_direct_handle(
        isolate: Ptr<Isolate>,
        mut input: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeDirectHandle<Number> {
        loop {
            if is_number(input.deref_object()) {
                return MaybeDirectHandle::from_direct_handle_2(cast::<
                    Number,
                    Self,
                    _,
                    DirectHandle<Number, Handle<Number>>,
                >(input));
            }
            if is_string(input.deref_object()) {
                return MaybeDirectHandle::from_direct_handle_2(String::to_number_direct_handle(
                    isolate,
                    cast::<String, Self, _, _>(input),
                ));
            }
            if heap_object::is_oddball(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<Number, _>(Oddball::to_number_with_isolate(
                    isolate,
                    cast::<Oddball, Self, _, _>(input),
                ));
            }
            if is_symbol(input.deref_object()) {
                throw_new_error!(isolate, new_type_error(MessageTemplate::SymbolToNumber));
            }
            if is_bigint(input.deref_object()) {
                throw_new_error!(isolate, new_type_error(MessageTemplate::BigIntToNumber));
            }
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_6!(
                input.p(),
                JSReceiver::to_primitive_direct_handle(
                    isolate,
                    cast::<JSReceiver, Self, _, _>(input),
                    ToPrimitiveHint::Number
                )
            );
        }
    }

    pub unsafe fn convert_to_number_handle(isolate: Ptr<Isolate>, mut input: Handle<Self>) -> MaybeHandle<Number> {
        loop {
            if is_number(input.deref_object()) {
                return MaybeHandle::from_handle_2(cast::<Number, Self, _, Handle<Number>>(input));
            }
            if is_string(input.deref_object()) {
                return MaybeHandle::from_handle_2(String::to_number_handle(
                    isolate,
                    cast::<String, Self, _, _>(input),
                ));
            }
            if heap_object::is_oddball(input.deref_object()) {
                return MaybeHandle::from_handle_2(Oddball::to_number_with_isolate(
                    isolate,
                    DirectHandle::from_handle(cast::<Oddball, Self, _, Handle_2<Oddball>>(input)),
                ));
            }
            if is_symbol(input.deref_object()) {
                throw_new_error_2!(isolate, new_type_error(MessageTemplate::SymbolToNumber));
            }
            if is_bigint(input.deref_object()) {
                throw_new_error_2!(isolate, new_type_error(MessageTemplate::BigIntToNumber));
            }
            if !JSReceiver::to_primitive_handle(isolate, cast::<JSReceiver, Self, _, _>(input), ToPrimitiveHint::Number)
                .to_2(input.p())
            {
                // DCHECK((isolate)->has_exception());
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
    }

    pub unsafe fn convert_to_numeric_direct_handle(
        isolate: Ptr<Isolate>,
        mut input: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeDirectHandle<Numeric> {
        loop {
            if is_number(input.deref_object()) {
                return MaybeDirectHandle::from_direct_handle_number(cast::<Number, Self, _, _>(input));
            }
            if is_string(input.deref_object()) {
                return MaybeDirectHandle::from_direct_handle_number(String::to_number_direct_handle(
                    isolate,
                    cast::<String, Self, _, _>(input),
                ));
            }
            if heap_object::is_oddball(input.deref_object()) {
                return MaybeDirectHandle::from_handle_number(Oddball::to_number_with_isolate(
                    isolate,
                    cast::<Oddball, Self, _, _>(input),
                ));
            }
            if is_symbol(input.deref_object()) {
                throw_new_error!(isolate, new_type_error(MessageTemplate::SymbolToNumber));
            }
            if is_bigint(input.deref_object()) {
                return MaybeDirectHandle::<Numeric>::from_direct_handle_bigint(cast::<BigInt, Self, _, _>(input));
            }
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_6!(
                input.p(),
                JSReceiver::to_primitive_direct_handle(
                    isolate,
                    cast::<JSReceiver, Self, _, _>(input),
                    ToPrimitiveHint::Number
                )
            );
        }
    }

    pub unsafe fn convert_to_numeric_handle(isolate: Ptr<Isolate>, mut input: Handle<Self>) -> MaybeHandle<Numeric> {
        loop {
            if is_number(input.deref_object()) {
                return MaybeHandle::from_handle_number(cast::<Number, Self, _, _>(input));
            }
            if is_string(input.deref_object()) {
                return MaybeHandle::from_handle_number(String::to_number_handle(
                    isolate,
                    cast::<String, Self, _, _>(input),
                ));
            }
            if heap_object::is_oddball(input.deref_object()) {
                return MaybeHandle::from_handle_number(Oddball::to_number_with_isolate(
                    isolate,
                    DirectHandle::from_handle(cast::<Oddball, Self, _, Handle_2<Oddball>>(input)),
                ));
            }
            if is_symbol(input.deref_object()) {
                throw_new_error_2!(isolate, new_type_error(MessageTemplate::SymbolToNumber));
            }
            if is_bigint(input.deref_object()) {
                return MaybeHandle::from_handle(cast::<BigInt, Self, _, Handle_2<BigInt>>(input));
            }
            if !JSReceiver::to_primitive_handle(isolate, cast::<JSReceiver, Self, _, _>(input), ToPrimitiveHint::Number)
                .to_2(input.p())
            {
                // DCHECK((isolate)->has_exception());
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
    }

    pub unsafe fn convert_to_integer_direct_handle(
        isolate: Ptr<Isolate>,
        mut input: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeDirectHandle<Number> {
        if !Self::convert_to_number_direct_handle(isolate, input).to_number(input.p()) {
            // DCHECK((isolate)->has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if is_smi_object(input.deref_object()) {
            return MaybeDirectHandle::from_direct_handle_smi(cast::<Smi, Self, _, _>(input));
        }
        MaybeDirectHandle::from_handle::<Number, _>(isolate.factory().new_number_young(double_to_integer(
            cast::<HeapNumber, Self, _, Tagged<HeapNumber>>(input.deref_object()).value(),
        )))
    }

    pub unsafe fn convert_to_integer_handle(isolate: Ptr<Isolate>, mut input: Handle<Self>) -> MaybeHandle<Number> {
        assign_return_on_exception!(input.p(), Self::convert_to_number_handle(isolate, input), Handle<Number>);
        if is_smi_object(input.deref_object()) {
            return MaybeHandle::from_handle_smi(cast::<Smi, Self, _, _>(input));
        }
        MaybeHandle::from_handle_2(isolate.factory().new_number_young(double_to_integer(
            cast::<HeapNumber, Self, _, Tagged<HeapNumber>>(input.deref_object()).value(),
        )))
    }

    pub unsafe fn convert_to_int32_direct_handle(
        isolate: Ptr<Isolate>,
        mut input: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeDirectHandle<Number> {
        if !Self::convert_to_number_direct_handle(isolate, input).to_number(input.p()) {
            // DCHECK((isolate)->has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if is_smi_object(input.deref_object()) {
            return MaybeDirectHandle::from_direct_handle_smi(cast::<Smi, Self, _, _>(input));
        }
        MaybeDirectHandle::from_handle::<Number, _>(isolate.factory().new_number_from_int(double_to_int32(
            cast::<HeapNumber, Self, _, Tagged<HeapNumber>>(input.deref_object()).value(),
        )))
    }

    pub unsafe fn convert_to_int32_handle(isolate: Ptr<Isolate>, mut input: Handle<Self>) -> MaybeHandle<Number> {
        assign_return_on_exception!(input.p(), Self::convert_to_number_handle(isolate, input), Handle<Number>);
        if is_smi_object(input.deref_object()) {
            return MaybeHandle::from_handle_smi(cast::<Smi, Self, _, _>(input));
        }
        MaybeHandle::from_handle_2(isolate.factory().new_number_from_int(double_to_int32(
            cast::<HeapNumber, Self, _, Tagged<HeapNumber>>(input.deref_object()).value(),
        )))
    }

    pub unsafe fn convert_to_uint32_direct_handle(
        isolate: Ptr<Isolate>,
        mut input: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeDirectHandle<Number> {
        if !Self::convert_to_number_direct_handle(isolate, input).to_number(input.p()) {
            // DCHECK((isolate)->has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if is_smi_object(input.deref_object()) && Smi::to_int(input.deref_object()) >= 0 {
            return MaybeDirectHandle::from_direct_handle_smi(cast::<Smi, Self, _, _>(input));
        }
        MaybeDirectHandle::from_handle::<Number, _>(isolate.factory().new_number_from_uint_young(double_to_uint32(
            Self::number_value(cast::<Number, Self, _, _>(input.deref_object())),
        )))
    }

    pub unsafe fn convert_to_uint32_handle(isolate: Ptr<Isolate>, mut input: Handle<Self>) -> MaybeHandle<Number> {
        assign_return_on_exception!(input.p(), Self::convert_to_number_handle(isolate, input), Handle<Number>);
        if is_smi_object(input.deref_object()) && Smi::to_int(input.deref_object()) >= 0 {
            return MaybeHandle::from_handle_smi(cast::<Smi, Self, _, _>(input));
        }
        MaybeHandle::from_handle_2(isolate.factory().new_number_from_uint_young(double_to_uint32(Self::number_value(
            cast::<Number, Self, _, _>(input.deref_object()),
        ))))
    }

    pub unsafe fn convert_to_name_direct_handle(
        isolate: Ptr<Isolate>,
        mut input: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeDirectHandle<Name> {
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_6!(
            input.p(),
            Self::to_primitive_object_direct_handle(isolate, input, ToPrimitiveHint::String)
        );
        if is_name(input.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(cast::<Name, Self, _, DirectHandle<Name>>(input));
        }
        MaybeDirectHandle::from_maybe_direct_handle(Self::to_string_object_direct_handle(isolate, input))
    }

    pub unsafe fn convert_to_name_handle(isolate: Ptr<Isolate>, mut input: Handle<Self>) -> MaybeHandle<Name> {
        if !Self::to_primitive_object_handle(isolate, input, ToPrimitiveHint::String).to_2(input.p()) {
            // DCHECK((isolate)->has_exception());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if is_name(input.deref_object()) {
            return MaybeHandle::from_handle(cast::<Name, Self, _, Handle_2<Name>>(input));
        }
        MaybeHandle::from_maybe_handle(Self::to_string_object_handle(isolate, input))
    }

    /// ES6 7.1.14
    pub unsafe fn convert_to_property_key_direct_handle(
        isolate: Ptr<Isolate>,
        value: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let key be ToPrimitive(argument, hint String).
        let maybe_key = Self::to_primitive_object_direct_handle(isolate, value, ToPrimitiveHint::String);
        // 2. ReturnIfAbrupt(key).
        let mut key = DirectHandle::<Self, Handle<Self>>::new();
        if !maybe_key.to_handle_direct_handle_ptr(key.p()) {
            return MaybeDirectHandle::from_direct_handle_2(key);
        }
        // 3. If Type(key) is Symbol, then return key.
        if is_symbol(key.deref_object()) {
            return MaybeDirectHandle::from_direct_handle_2(key);
        }
        // 4. Return ToString(key).
        // Extending spec'ed behavior, we'd be happy to return an element index.
        if is_smi_object(key.deref_object()) {
            return MaybeDirectHandle::from_direct_handle_2(key);
        }
        if is_heap_number(key.deref_object()) {
            let mut uint_value: u32 = 0;
            if Self::to_array_length(value.deref_object(), uint_value.p()) && uint_value <= Smi::MAX_VALUE as u32 {
                return MaybeDirectHandle::from_direct_handle_2(
                    DirectHandle::<Self, Handle<Self>>::with_object_object(
                        TaggedObject::from_tagged_impl(Smi::from_int(uint_value as i32).base),
                        isolate,
                    ),
                );
            }
        }
        MaybeDirectHandle::from_maybe_direct_handle(Self::to_string_object_direct_handle(isolate, key))
    }

    pub unsafe fn convert_to_property_key_handle(isolate: Ptr<Isolate>, value: Handle<Self>) -> MaybeHandle<Self> {
        // 1. Let key be ToPrimitive(argument, hint String).
        let maybe_key = Self::to_primitive_object_handle(isolate, value, ToPrimitiveHint::String);
        // 2. ReturnIfAbrupt(key).
        let mut key = Handle::<Self>::new();
        if !maybe_key.to_handle_2(key.p()) {
            return MaybeHandle::from_handle_2(key);
        }
        // 3. If Type(key) is Symbol, then return key.
        if is_symbol(key.deref_object()) {
            return MaybeHandle::from_handle_2(key);
        }
        // 4. Return ToString(key).
        // Extending spec'ed behavior, we'd be happy to return an element index.
        if is_smi_object(key.deref_object()) {
            return MaybeHandle::from_handle_2(key);
        }
        if is_heap_number(key.deref_object()) {
            let mut uint_value: u32 = 0;
            if Self::to_array_length(value.deref_object(), uint_value.p()) && uint_value <= Smi::MAX_VALUE as u32 {
                return MaybeHandle::from_handle_2(Handle::<Self>::with_object_object(
                    TaggedObject::from_tagged_impl(Smi::from_int(uint_value as i32).base),
                    isolate,
                ));
            }
        }
        MaybeHandle::from_maybe_handle(Self::to_string_object_handle(isolate, key))
    }

    pub unsafe fn convert_to_string_direct_handle(
        isolate: Ptr<Isolate>,
        mut input: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeDirectHandle<String> {
        loop {
            // DCHECK(!is_wasm_null(*input));
            if heap_object::is_oddball(input.deref_object()) {
                let result = <DirectHandle<String>>::with_object(
                    cast::<Oddball, Self, _, DirectHandle<Oddball>>(input).to_string(),
                    isolate,
                );
                return MaybeDirectHandle::from_direct_handle(result);
            }
            if is_number(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String, _>(
                    isolate.factory().number_to_string_with_number(input, NumberCacheMode::Both),
                );
            }
            if is_symbol(input.deref_object()) {
                throw_new_error!(isolate, new_type_error(MessageTemplate::SymbolToString));
            }
            if is_bigint(input.deref_object()) {
                return MaybeDirectHandle::from_maybe_handle(BigInt::to_string(
                    isolate,
                    cast::<BigInt, Self, _, _>(input),
                    10,
                    ShouldThrow::ThrowOnError,
                ));
            }
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_6!(
                input.p(),
                JSReceiver::to_primitive_direct_handle(
                    isolate,
                    cast::<JSReceiver, Self, _, _>(input),
                    ToPrimitiveHint::String
                )
            );
            // The previous isString() check happened in Object::ToString and thus we
            // put it at the end of the loop in this helper.
            if is_string(input.deref_object()) {
                return MaybeDirectHandle::from_direct_handle(cast::<String, Self, _, DirectHandle<String>>(input));
            }
        }
    }

    pub unsafe fn convert_to_string_handle(isolate: Ptr<Isolate>, mut input: Handle<Self>) -> MaybeHandle<String> {
        loop {
            // DCHECK(!is_wasm_null(*input));
            if heap_object::is_oddball(input.deref_object()) {
                let result =
                    Handle_2::with_object(cast::<Oddball, Self, _, Handle_2<Oddball>>(input).to_string(), isolate);
                return MaybeHandle::from_handle(result);
            }
            if is_number(input.deref_object()) {
                return MaybeHandle::from_handle(
                    isolate
                        .factory()
                        .number_to_string_with_number(DirectHandle::from_handle(input), NumberCacheMode::Both),
                );
            }
            if is_symbol(input.deref_object()) {
                throw_new_error_2!(isolate, new_type_error(MessageTemplate::SymbolToString));
            }
            if is_bigint(input.deref_object()) {
                return BigInt::to_string(
                    isolate,
                    DirectHandle::from_handle(cast::<BigInt, Self, _, Handle_2<BigInt>>(input)),
                    10,
                    ShouldThrow::ThrowOnError,
                );
            }
            if !JSReceiver::to_primitive_handle(isolate, cast::<JSReceiver, Self, _, _>(input), ToPrimitiveHint::String)
                .to_2(input.p())
            {
                // DCHECK((isolate)->has_exception());
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // The previous isString() check happened in Object::ToString and thus we
            // put it at the end of the loop in this helper.
            if is_string(input.deref_object()) {
                return MaybeHandle::from_handle(cast::<String, Self, _, Handle_2<String>>(input));
            }
        }
    }
}

pub unsafe fn is_error_object(isolate: Ptr<Isolate>, object: DirectHandle<Object, Handle<Object>>) -> bool {
    if !is_js_object(object.deref_object()) {
        return false;
    }
    ErrorUtils::has_error_stack_symbol_own_property(isolate, cast::<JSObject, Object, _, _>(object))
}

pub unsafe fn as_string_or_empty(
    isolate: Ptr<Isolate>,
    object: DirectHandle<Object, Handle<Object>>,
) -> DirectHandle<String> {
    if is_string(object.deref_object()) {
        cast::<String, Object, _, DirectHandle<String>>(object)
    } else {
        <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().empty_string())
    }
}

pub unsafe fn no_side_effects_error_to_string(
    isolate: Ptr<Isolate>,
    error: DirectHandle<JSReceiver>,
) -> DirectHandle<String> {
    let name_key = <DirectHandle<Name>>::from_handle_internalized_string(isolate.factory().name_string());
    let name = DirectHandle::<Object, Handle<Object>>::from_handle(JSReceiver::get_data_property_isolate(
        isolate,
        error,
        name_key,
        AllowAllocation::new(true),
    ));
    let name_str = as_string_or_empty(isolate, name);
    let msg_key = <DirectHandle<Name>>::from_handle_internalized_string(isolate.factory().message_string());
    let msg = DirectHandle::<Object, Handle<Object>>::from_handle(JSReceiver::get_data_property_isolate(
        isolate,
        error,
        msg_key,
        AllowAllocation::new(true),
    ));
    let msg_str = as_string_or_empty(isolate, msg);
    if name_str.length() == 0 {
        return msg_str;
    }
    if msg_str.length() == 0 {
        return name_str;
    }
    let error_suffix_size = rt::len(ERROR_SUFFIX.p()) as u32;
    let suffix_size = error_suffix_size.min(msg_str.length());
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    // ": "
    if name_str.length().wrapping_add(suffix_size).wrapping_add(2) > String::MAX_LENGTH {
        let connector_size = rt::len(NO_SIDE_EFFECTS_ERROR_TO_STRING_CONNECTOR.p()) as i32;
        let truncated_name = <DirectHandle<String>>::from_handle(isolate.factory().new_proper_sub_string(
            name_str,
            0,
            name_str.length().wrapping_sub(error_suffix_size).wrapping_sub(connector_size as u32),
        ));
        builder.append_string_string(truncated_name);
        builder.append_c_string_literal::<7, 7>(NO_SIDE_EFFECTS_ERROR_TO_STRING_CONNECTOR.p());
        builder.append_c_string_literal::<22, 22>(ERROR_SUFFIX.p());
    } else {
        builder.append_string_string(name_str);
        builder.append_c_string_literal::<3, 3>(Ptr::new(rt::literal(b": \0")));
        if (builder.length() as u32).wrapping_add(msg_str.length()) <= String::MAX_LENGTH {
            builder.append_string_string(msg_str);
        } else {
            builder.append_c_string_literal::<22, 22>(ERROR_SUFFIX.p());
        }
    }
    builder.finish(ShouldThrow::ThrowOnError).to_handle_checked()
}

pub static ERROR_SUFFIX: rt::Const<[i8; 22]> = rt::Const::new(rt::chars(b"<a very large string>"));

pub static NO_SIDE_EFFECTS_ERROR_TO_STRING_CONNECTOR: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"... : "));

impl Object {
    pub unsafe fn no_side_effects_to_maybe_string(
        isolate: Ptr<Isolate>,
        input: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeDirectHandle<String> {
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        if is_any_hole(input.deref_object()) {
            if is_the_hole_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String, _>(
                    isolate.factory().new_string_from_ascii_checked(c"TheHole".p(), AllocationType::Young),
                );
            }
            if is_property_cell_hole_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String, _>(
                    isolate.factory().new_string_from_ascii_checked(c"PropertyCellHole".p(), AllocationType::Young),
                );
            }
            if is_hash_table_hole_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String, _>(
                    isolate.factory().new_string_from_ascii_checked(c"HashTableHole".p(), AllocationType::Young),
                );
            }
            if is_promise_hole_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String, _>(
                    isolate.factory().new_string_from_ascii_checked(c"PromiseHole".p(), AllocationType::Young),
                );
            }
            if is_tdz_hole_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String, _>(
                    isolate.factory().new_string_from_ascii_checked(c"TdzHole".p(), AllocationType::Young),
                );
            }
            if is_exception_hole_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String, _>(
                    isolate.factory().new_string_from_ascii_checked(c"ExceptionHole".p(), AllocationType::Young),
                );
            }
            if is_termination_exception_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String, _>(
                    isolate.factory().new_string_from_ascii_checked(c"TerminationException".p(), AllocationType::Young),
                );
            }
            if is_uninitialized_hole_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String, _>(
                    isolate.factory().new_string_from_ascii_checked(c"UninitializedHole".p(), AllocationType::Young),
                );
            }
            if is_arguments_marker_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String, _>(
                    isolate.factory().new_string_from_ascii_checked(c"ArgumentsMarker".p(), AllocationType::Young),
                );
            }
            if is_optimized_out_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String, _>(
                    isolate.factory().new_string_from_ascii_checked(c"OptimizedOut".p(), AllocationType::Young),
                );
            }
            if is_stale_register_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String, _>(
                    isolate.factory().new_string_from_ascii_checked(c"StaleRegister".p(), AllocationType::Young),
                );
            }
            if is_self_reference_marker_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String, _>(
                    isolate.factory().new_string_from_ascii_checked(c"SelfReferenceMarker".p(), AllocationType::Young),
                );
            }
            if is_basic_block_counters_marker_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String, _>(
                    isolate
                        .factory()
                        .new_string_from_ascii_checked(c"BasicBlockCountersMarker".p(), AllocationType::Young),
                );
            }
            unreachable!();
        } else if is_string(input.deref_object())
            || is_number(input.deref_object())
            || heap_object::is_oddball(input.deref_object())
        {
            return MaybeDirectHandle::from_direct_handle(
                Self::to_string_object_direct_handle(isolate, input).to_handle_checked(),
            );
        } else if is_js_proxy(input.deref_object()) {
            let mut curr_input = input;
            loop {
                let target = cast::<JSProxy, Self, _, DirectHandle<JSProxy>>(curr_input).target().base;
                curr_input = DirectHandle::<Self, Handle<Self>>::from_direct_handle_heap_object(direct_handle_tagged(
                    target, isolate,
                ));
                if !is_js_proxy(curr_input.deref_object()) {
                    break;
                }
            }
            return Self::no_side_effects_to_maybe_string(isolate, curr_input);
        } else if is_bigint(input.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(BigInt::no_side_effects_to_string(
                isolate,
                cast::<BigInt, Self, _, _>(input),
            ));
        } else if is_js_function_or_bound_function_or_wrapped_function(input.deref_object()) {
            // -- F u n c t i o n
            let mut fun_str = <DirectHandle<String>>::new();
            if is_js_bound_function(input.deref_object()) {
                fun_str = JSBoundFunction::to_string(isolate, cast::<JSBoundFunction, Self, _, _>(input));
            } else if is_js_wrapped_function(input.deref_object()) {
                fun_str = JSWrappedFunction::to_string(isolate, cast::<JSWrappedFunction, Self, _, _>(input));
            } else if !JSFunction::to_string(isolate, cast::<JSFunction, Self, _, _>(input), ShouldThrow::DontThrow)
                .to_handle(fun_str.p())
            {
                return MaybeDirectHandle::new();
            }
            if fun_str.length() > 128 {
                rt::local!(builder = IncrementalStringBuilder::construct(isolate));
                builder.append_string_string(isolate.factory().new_sub_string_direct_handle(fun_str, 0, 111));
                builder.append_c_string_literal::<16, 16>(Ptr::new(rt::literal(b"...<omitted>...\0")));
                builder.append_string_string(isolate.factory().new_sub_string_direct_handle(
                    fun_str,
                    fun_str.length().wrapping_sub(2),
                    fun_str.length(),
                ));
                return MaybeDirectHandle::from_direct_handle(
                    builder.finish(ShouldThrow::ThrowOnError).to_handle_checked(),
                );
            }
            return MaybeDirectHandle::from_direct_handle(fun_str);
        } else if is_symbol(input.deref_object()) {
            // -- S y m b o l
            let symbol = cast::<Symbol, Self, _, DirectHandle<Symbol>>(input);
            if symbol.is_any_private_name() {
                return MaybeDirectHandle::from_direct_handle(<DirectHandle<String>>::with_object(
                    cast::<String, Union<String, Undefined>, _, Tagged<String>>(symbol.description()),
                    isolate,
                ));
            }
            rt::local!(builder = IncrementalStringBuilder::construct(isolate));
            builder.append_c_string_literal::<8, 8>(Ptr::new(rt::literal(b"Symbol(\0")));
            if is_string_heap_object(symbol.description().base) {
                let description = <DirectHandle<String>>::with_object(
                    cast::<String, Union<String, Undefined>, _, Tagged<String>>(symbol.description()),
                    isolate,
                );
                if description.length() > 128 {
                    builder.append_string_string(isolate.factory().new_sub_string_direct_handle(description, 0, 56));
                    builder.append_c_string_literal::<16, 16>(Ptr::new(rt::literal(b"...<omitted>...\0")));
                    builder.append_string_string(isolate.factory().new_sub_string_direct_handle(
                        description,
                        description.length().wrapping_sub(56),
                        description.length(),
                    ));
                } else {
                    builder.append_string_string(description);
                }
            }
            builder.append_character(b')');
            return MaybeDirectHandle::from_direct_handle(
                builder.finish(ShouldThrow::ThrowOnError).to_handle_checked(),
            );
        } else if is_js_receiver(input.deref_object()) {
            // -- J S R e c e i v e r
            let receiver = cast::<JSReceiver, Self, _, DirectHandle<JSReceiver>>(input);
            let to_string = DirectHandle::<Self, Handle<Self>>::from_handle(JSReceiver::get_data_property_isolate(
                isolate,
                receiver,
                DirectHandle::from_handle_internalized_string(isolate.factory().to_string_string()),
                AllowAllocation::new(true),
            ));
            if is_error_object(isolate, input)
                || to_string.deref_object().eq(isolate.error_to_string().deref().base.base)
            {
                // When internally formatting error objects, use a side-effects-free
                // version of Error.prototype.toString independent of the actually
                // installed toString method.
                return MaybeDirectHandle::from_direct_handle(no_side_effects_error_to_string(isolate, receiver));
            } else if to_string.deref_object().eq(isolate.object_to_string().deref().base.base) {
                let ctor = DirectHandle::<Self, Handle<Self>>::from_handle(JSReceiver::get_data_property_isolate(
                    isolate,
                    receiver,
                    DirectHandle::from_handle_internalized_string(isolate.factory().constructor_string()),
                    AllowAllocation::new(true),
                ));
                if is_js_function_or_bound_function_or_wrapped_function(ctor.deref_object()) {
                    let clear_exception_if_needed = move || {
                        if isolate.has_exception() && isolate.is_catchable_by_javascript(isolate.exception()) {
                            isolate.clear_exception();
                        }
                    };
                    let mut ctor_name = <DirectHandle<String>>::new();
                    let mut bound_fun = <DirectHandle<JSBoundFunction>>::new();
                    if try_cast_direct_handle::<
                        _,
                        _,
                        _,
                        _,
                        TaggedObject,
                        CastTraitsImpl<JSBoundFunction>,
                        CastTraitsJSBoundFunction,
                        CastTraitsJSBoundFunction,
                        (),
                        _,
                        _,
                    >(ctor, bound_fun.p())
                    {
                        if !JSBoundFunction::get_name(isolate, bound_fun).to_handle_direct_handle(ctor_name.p()) {
                            clear_exception_if_needed();
                            return MaybeDirectHandle::new();
                        }
                    } else {
                        let mut js_fun = <DirectHandle<JSFunction>>::new();
                        if try_cast_direct_handle::<
                            _,
                            _,
                            _,
                            _,
                            TaggedObject,
                            CastTraitsImpl<JSFunction>,
                            CastTraitsJSFunction,
                            CastTraitsJSFunction,
                            (),
                            _,
                            _,
                        >(ctor, js_fun.p())
                        {
                            ctor_name = <DirectHandle<String>>::from_handle(JSFunction::get_name(isolate, js_fun));
                        } else {
                            let mut wrapped_fun = <DirectHandle<JSWrappedFunction>>::new();
                            if try_cast_direct_handle::<
                                _,
                                _,
                                _,
                                _,
                                TaggedObject,
                                CastTraitsImpl<JSWrappedFunction>,
                                CastTraitsJSWrappedFunction,
                                CastTraitsJSWrappedFunction,
                                (),
                                _,
                                _,
                            >(ctor, wrapped_fun.p())
                            {
                                if !JSWrappedFunction::get_name(isolate, wrapped_fun)
                                    .to_handle_direct_handle(ctor_name.p())
                                {
                                    clear_exception_if_needed();
                                    return MaybeDirectHandle::new();
                                }
                            } else {
                                unreachable!();
                            }
                        }
                    }
                    if ctor_name.length() != 0 {
                        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
                        builder.append_c_string_literal::<3, 3>(Ptr::new(rt::literal(b"#<\0")));
                        builder.append_string_string(ctor_name);
                        builder.append_character(b'>');
                        let mut result = <DirectHandle<String>>::new();
                        if builder.finish(ShouldThrow::ThrowOnError).to_handle(result.p()) {
                            return MaybeDirectHandle::from_direct_handle(result);
                        }
                        clear_exception_if_needed();
                        return MaybeDirectHandle::new();
                    }
                }
            }
        }
        MaybeDirectHandle::new()
    }

    pub unsafe fn no_side_effects_to_string(
        isolate: Ptr<Isolate>,
        input: DirectHandle<Self, Handle<Self>>,
    ) -> DirectHandle<String> {
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        // Try to convert input to a meaningful string.
        let maybe_string = Self::no_side_effects_to_maybe_string(isolate, input);
        let mut string_handle = <DirectHandle<String>>::new();
        if maybe_string.to_handle(string_handle.p()) {
            return string_handle;
        }
        // At this point, input is either none of the above or a JSReceiver.

        let receiver: DirectHandle<JSReceiver> = if is_js_receiver(input.deref_object()) {
            cast::<JSReceiver, Self, _, DirectHandle<JSReceiver>>(input)
        } else {
            // This is the only case where Object::ToObject throws.
            rt::dcheck!(!is_smi_object(input.deref_object()));
            let constructor_function_index =
                cast::<HeapObject, Self, _, DirectHandle<HeapObject>>(input).map().get_constructor_function_index();
            if constructor_function_index == Map::NO_CONSTRUCTOR_FUNCTION_INDEX {
                return DirectHandle::from_handle(
                    isolate.factory().new_string_from_ascii_checked(c"[object Unknown]".p(), AllocationType::Young),
                );
            }
            <DirectHandle<JSReceiver>>::from_handle(
                Self::to_object_impl(isolate, input, Ptr::null()).to_handle_checked(),
            )
        };
        let builtin_tag = direct_handle_tagged::<String, _, Handle_2<String>>(receiver.class_name(), isolate);
        let tag_obj = DirectHandle::<Self, Handle<Self>>::from_handle(JSReceiver::get_data_property_isolate(
            isolate,
            receiver,
            DirectHandle::from_handle_symbol(isolate.factory().to_string_tag_symbol()),
            AllowAllocation::new(true),
        ));
        let tag: DirectHandle<String> = if is_string(tag_obj.deref_object()) {
            cast::<String, Self, _, DirectHandle<String>>(tag_obj)
        } else {
            builtin_tag
        };
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        builder.append_c_string_literal::<9, 9>(Ptr::new(rt::literal(b"[object \0")));
        // This threshold must be sufficiently far below String::MAX_LENGTH that
        // the {builder}'s result can never exceed that limit.
        let max_printed_string_length: i32 = 1000;
        builder.append_string_capped(tag, max_printed_string_length as u32);
        builder.append_character(b']');
        builder.finish(ShouldThrow::ThrowOnError).to_handle_checked()
    }

    pub unsafe fn convert_to_length(
        isolate: Ptr<Isolate>,
        mut input: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeHandle<Number> {
        if !Self::to_number_object_direct_handle(isolate, input).to_number(input.p()) {
            rt::dcheck!(isolate.has_exception());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if is_smi_object(input.deref_object()) {
            let value = Smi::to_int(input.deref_object()).max(0);
            return MaybeHandle::from_handle_smi(handle(Smi::from_int(value), isolate));
        }
        let mut len = double_to_integer(cast::<HeapNumber, Self, _, Tagged<HeapNumber>>(input.deref_object()).value());
        if len <= 0.0 {
            return MaybeHandle::from_handle_smi(handle(Smi::zero(), isolate));
        } else if len >= MAX_SAFE_INTEGER {
            len = MAX_SAFE_INTEGER;
        }
        MaybeHandle::from_handle_2(isolate.factory().new_number_young(len))
    }

    pub unsafe fn convert_to_index_direct_handle(
        isolate: Ptr<Isolate>,
        mut input: DirectHandle<Self, Handle<Self>>,
        error_index: MessageTemplate,
    ) -> MaybeDirectHandle<Number> {
        if is_undefined_object(input.deref_object()) {
            return MaybeDirectHandle::from_direct_handle_2(DirectHandle::<Number, Handle<Number>>::with_object(
                TaggedUnion::<Number, TaggedObject>::from_tagged_smi(Smi::zero()),
                isolate,
            ));
        }
        if !Self::to_number_object_direct_handle(isolate, input).to_number(input.p()) {
            // DCHECK((isolate)->has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if is_smi_object(input.deref_object()) && Smi::to_int(input.deref_object()) >= 0 {
            return MaybeDirectHandle::from_direct_handle_smi(cast::<Smi, Self, _, _>(input));
        }
        let len = double_to_integer(Self::number_value(cast::<Number, Self, _, _>(input.deref_object())));
        let js_len = DirectHandle::<Number, Handle<Number>>::from_handle(isolate.factory().new_number_young(len));
        if len < 0.0 || len > MAX_SAFE_INTEGER {
            throw_new_error!(isolate, new_range_error_with_args_number_direct_handle(error_index, js_len));
        }
        MaybeDirectHandle::from_direct_handle_2(js_len)
    }

    pub unsafe fn convert_to_index_handle(
        isolate: Ptr<Isolate>,
        mut input: Handle<Self>,
        error_index: MessageTemplate,
    ) -> MaybeHandle<Number> {
        if is_undefined_object(input.deref_object()) {
            return MaybeHandle::from_handle_2(Handle::with_object(
                TaggedUnion::<Number, TaggedObject>::from_tagged_smi(Smi::zero()),
                isolate,
            ));
        }
        assign_return_on_exception!(input.p(), Self::to_number_object_handle(isolate, input), Handle<Number>);
        if is_smi_object(input.deref_object()) && Smi::to_int(input.deref_object()) >= 0 {
            return MaybeHandle::from_handle_smi(cast::<Smi, Self, _, _>(input));
        }
        let len = double_to_integer(Self::number_value(cast::<Number, Self, _, _>(input.deref_object())));
        let js_len = isolate.factory().new_number_young(len);
        if len < 0.0 || len > MAX_SAFE_INTEGER {
            throw_new_error_4!(isolate, new_range_error_with_args_number_handle(error_index, js_len));
        }
        MaybeHandle::from_handle_2(js_len)
    }

    pub unsafe fn to_boolean(obj: TaggedObject, isolate: Ptr<Isolate>) -> TaggedObject {
        if is_boolean(obj) {
            return obj;
        }
        TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(Self::boolean_value(obj, isolate)).base.base)
    }
}

/// TODO(bmeurer): Maybe we should introduce a marker interface Number,
/// where we put all these methods at some point?
pub unsafe fn strict_number_compare(x: f64, y: f64) -> ComparisonResult {
    if isnan_f64(x) || isnan_f64(y) {
        ComparisonResult::Undefined
    } else if x < y {
        ComparisonResult::LessThan
    } else if x > y {
        ComparisonResult::GreaterThan
    } else {
        ComparisonResult::Equal
    }
}

/// See Number case of ES6#sec-strict-equality-comparison
/// Returns false if x or y is NaN, treats -0.0 as equal to 0.0.
pub unsafe fn strict_number_equals(x: f64, y: f64) -> bool {
    // Must check explicitly for NaN's on Windows, but -0 works fine.
    if isnan_f64(x) || isnan_f64(y) {
        return false;
    }
    x == y
}

pub unsafe fn strict_number_equals_number(
    x: TaggedUnion<Number, TaggedObject>,
    y: TaggedUnion<Number, TaggedObject>,
) -> bool {
    strict_number_equals(Object::number_value(x), Object::number_value(y))
}

pub unsafe fn strict_number_equals_number_direct_handle(
    x: DirectHandle<Number, Handle<Number>>,
    y: DirectHandle<Number, Handle<Number>>,
) -> bool {
    strict_number_equals_number(x.deref(), y.deref())
}

pub unsafe fn reverse(result: ComparisonResult) -> ComparisonResult {
    if matches!(result, ComparisonResult::LessThan) {
        return ComparisonResult::GreaterThan;
    }
    if matches!(result, ComparisonResult::GreaterThan) {
        return ComparisonResult::LessThan;
    }
    result
}

impl Object {
    pub unsafe fn compare(
        isolate: Ptr<Isolate>,
        mut x: DirectHandle<Self, Handle<Self>>,
        mut y: DirectHandle<Self, Handle<Self>>,
    ) -> Maybe<ComparisonResult> {
        // ES6 section 7.2.11 Abstract Relational Comparison step 3 and 4.
        if !Self::to_primitive_object_direct_handle(isolate, x, ToPrimitiveHint::Number)
            .to_handle_direct_handle_ptr(x.p())
            || !Self::to_primitive_object_direct_handle(isolate, y, ToPrimitiveHint::Number)
                .to_handle_direct_handle_ptr(y.p())
        {
            return nothing::<ComparisonResult>();
        }
        if is_string(x.deref_object()) && is_string(y.deref_object()) {
            // ES6 section 7.2.11 Abstract Relational Comparison step 5.
            return just(String::compare(isolate, cast::<String, Self, _, _>(x), cast::<String, Self, _, _>(y)));
        }
        if is_bigint(x.deref_object()) && is_string(y.deref_object()) {
            return BigInt::compare_to_string(isolate, cast::<BigInt, Self, _, _>(x), cast::<String, Self, _, _>(y));
        }
        if is_string(x.deref_object()) && is_bigint(y.deref_object()) {
            let maybe_result =
                BigInt::compare_to_string(isolate, cast::<BigInt, Self, _, _>(y), cast::<String, Self, _, _>(x));
            let mut result = ComparisonResult::Equal;
            if maybe_result.to(result.p()) {
                return just(reverse(result));
            } else {
                return nothing::<ComparisonResult>();
            }
        }
        // ES6 section 7.2.11 Abstract Relational Comparison step 6.
        if !Self::to_numeric_direct_handle(isolate, x).to_handle_direct_handle_ptr(x.p())
            || !Self::to_numeric_direct_handle(isolate, y).to_handle_direct_handle_ptr(y.p())
        {
            return nothing::<ComparisonResult>();
        }
        let x_is_number = is_number(x.deref_object());
        let y_is_number = is_number(y.deref_object());
        if x_is_number && y_is_number {
            just(strict_number_compare(
                Self::number_value_object(x.deref_object()),
                Self::number_value_object(y.deref_object()),
            ))
        } else if !x_is_number && !y_is_number {
            just(BigInt::compare_to_bigint(cast::<BigInt, Self, _, _>(x), cast::<BigInt, Self, _, _>(y)))
        } else if x_is_number {
            just(reverse(BigInt::compare_to_number(cast::<BigInt, Self, _, _>(y), x)))
        } else {
            just(BigInt::compare_to_number(cast::<BigInt, Self, _, _>(x), y))
        }
    }

    pub unsafe fn equals(
        isolate: Ptr<Isolate>,
        mut x: DirectHandle<Self, Handle<Self>>,
        mut y: DirectHandle<Self, Handle<Self>>,
    ) -> Maybe<bool> {
        // This is the generic version of Abstract Equality Comparison. Must be in
        // sync with CodeStubAssembler::Equal.
        loop {
            if is_number(x.deref_object()) {
                if is_number(y.deref_object()) {
                    return just(strict_number_equals_number(
                        cast::<Number, Self, _, _>(x.deref_object()),
                        cast::<Number, Self, _, _>(y.deref_object()),
                    ));
                } else if is_boolean(y.deref_object()) {
                    return just(strict_number_equals_number(
                        cast::<Number, Self, _, _>(x.deref_object()),
                        cast::<Oddball, Self, _, DirectHandle<Oddball>>(y).to_number(),
                    ));
                } else if is_string(y.deref_object()) {
                    return just(strict_number_equals_number_direct_handle(
                        cast::<Number, Self, _, _>(x),
                        String::to_number_direct_handle(isolate, cast::<String, Self, _, _>(y)),
                    ));
                } else if is_bigint(y.deref_object()) {
                    return just(BigInt::equal_to_number(
                        cast::<BigInt, Self, _, _>(y),
                        DirectHandle::<Self, Handle<Self>>::from_direct_handle_number(cast::<Number, Self, _, _>(x)),
                    ));
                } else if is_js_receiver(y.deref_object()) {
                    if !JSReceiver::to_primitive_direct_handle(
                        isolate,
                        cast::<JSReceiver, Self, _, _>(y),
                        ToPrimitiveHint::Default,
                    )
                    .to_handle_direct_handle_ptr(y.p())
                    {
                        return nothing::<bool>();
                    }
                } else {
                    return just(false);
                }
            } else if is_string(x.deref_object()) {
                if is_string(y.deref_object()) {
                    return just(String::equals_isolate(
                        isolate,
                        cast::<String, Self, _, _>(x),
                        cast::<String, Self, _, _>(y),
                    ));
                } else if is_number(y.deref_object()) {
                    x = DirectHandle::<Self, Handle<Self>>::from_direct_handle_number(String::to_number_direct_handle(
                        isolate,
                        cast::<String, Self, _, _>(x),
                    ));
                    return just(strict_number_equals_number(
                        cast::<Number, Self, _, _>(x.deref_object()),
                        cast::<Number, Self, _, _>(y.deref_object()),
                    ));
                } else if is_boolean(y.deref_object()) {
                    x = DirectHandle::<Self, Handle<Self>>::from_direct_handle_number(String::to_number_direct_handle(
                        isolate,
                        cast::<String, Self, _, _>(x),
                    ));
                    return just(strict_number_equals_number(
                        cast::<Number, Self, _, _>(x.deref_object()),
                        cast::<Oddball, Self, _, DirectHandle<Oddball>>(y).to_number(),
                    ));
                } else if is_bigint(y.deref_object()) {
                    return BigInt::equal_to_string(
                        isolate,
                        cast::<BigInt, Self, _, _>(y),
                        cast::<String, Self, _, _>(x),
                    );
                } else if is_js_receiver(y.deref_object()) {
                    if !JSReceiver::to_primitive_direct_handle(
                        isolate,
                        cast::<JSReceiver, Self, _, _>(y),
                        ToPrimitiveHint::Default,
                    )
                    .to_handle_direct_handle_ptr(y.p())
                    {
                        return nothing::<bool>();
                    }
                } else {
                    return just(false);
                }
            } else if is_boolean(x.deref_object()) {
                if heap_object::is_oddball(y.deref_object()) {
                    return just(x.is_identical_to_direct_handle(y));
                } else if is_number(y.deref_object()) {
                    return just(strict_number_equals_number(
                        cast::<Oddball, Self, _, DirectHandle<Oddball>>(x).to_number(),
                        cast::<Number, Self, _, _>(y.deref_object()),
                    ));
                } else if is_string(y.deref_object()) {
                    y = DirectHandle::<Self, Handle<Self>>::from_direct_handle_number(String::to_number_direct_handle(
                        isolate,
                        cast::<String, Self, _, _>(y),
                    ));
                    return just(strict_number_equals_number(
                        cast::<Oddball, Self, _, DirectHandle<Oddball>>(x).to_number(),
                        cast::<Number, Self, _, _>(y.deref_object()),
                    ));
                } else if is_bigint(y.deref_object()) {
                    x = DirectHandle::<Self, Handle<Self>>::from_handle_number(Oddball::to_number_with_isolate(
                        isolate,
                        cast::<Oddball, Self, _, _>(x),
                    ));
                    return just(BigInt::equal_to_number(cast::<BigInt, Self, _, _>(y), x));
                } else if is_js_receiver(y.deref_object()) {
                    if !JSReceiver::to_primitive_direct_handle(
                        isolate,
                        cast::<JSReceiver, Self, _, _>(y),
                        ToPrimitiveHint::Default,
                    )
                    .to_handle_direct_handle_ptr(y.p())
                    {
                        return nothing::<bool>();
                    }
                    x = DirectHandle::<Self, Handle<Self>>::from_handle_number(Oddball::to_number_with_isolate(
                        isolate,
                        cast::<Oddball, Self, _, _>(x),
                    ));
                } else {
                    return just(false);
                }
            } else if is_symbol(x.deref_object()) {
                if is_symbol(y.deref_object()) {
                    return just(x.is_identical_to_direct_handle(y));
                } else if is_js_receiver(y.deref_object()) {
                    if !JSReceiver::to_primitive_direct_handle(
                        isolate,
                        cast::<JSReceiver, Self, _, _>(y),
                        ToPrimitiveHint::Default,
                    )
                    .to_handle_direct_handle_ptr(y.p())
                    {
                        return nothing::<bool>();
                    }
                } else {
                    return just(false);
                }
            } else if is_bigint(x.deref_object()) {
                if is_bigint(y.deref_object()) {
                    return just(BigInt::equal_to_bigint(
                        cast::<BigInt, Self, _, _>(x.deref_object()),
                        cast::<BigInt, Self, _, _>(y.deref_object()),
                    ));
                }
                return Self::equals(isolate, y, x);
            } else if is_js_receiver(x.deref_object()) {
                if is_js_receiver(y.deref_object()) {
                    return just(x.is_identical_to_direct_handle(y));
                } else if is_undetectable(y.deref_object()) {
                    return just(is_undetectable(x.deref_object()));
                } else if is_boolean(y.deref_object()) {
                    y = DirectHandle::<Self, Handle<Self>>::from_handle_number(Oddball::to_number_with_isolate(
                        isolate,
                        cast::<Oddball, Self, _, _>(y),
                    ));
                } else if !JSReceiver::to_primitive_direct_handle(
                    isolate,
                    cast::<JSReceiver, Self, _, _>(x),
                    ToPrimitiveHint::Default,
                )
                .to_handle_direct_handle_ptr(x.p())
                {
                    return nothing::<bool>();
                }
            } else {
                return just(is_undetectable(x.deref_object()) && is_undetectable(y.deref_object()));
            }
        }
    }

    pub unsafe fn strict_equals(obj: TaggedObject, that: TaggedObject) -> bool {
        if is_number(obj) {
            if !is_number(that) {
                return false;
            }
            return strict_number_equals_number(cast::<Number, Self, _, _>(obj), cast::<Number, Self, _, _>(that));
        } else if is_string(obj) {
            if !is_string(that) {
                return false;
            }
            return cast::<String, Self, _, Tagged<String>>(obj).equals(cast::<String, Self, _, _>(that));
        } else if is_bigint(obj) {
            if !is_bigint(that) {
                return false;
            }
            return BigInt::equal_to_bigint(cast::<BigInt, Self, _, _>(obj), cast::<BigInt, Self, _, _>(that));
        }
        obj.eq(that.base)
    }

    /// ES6 section 12.5.6 The typeof Operator
    pub unsafe fn type_of(isolate: Ptr<Isolate>, object: DirectHandle<Self, Handle<Self>>) -> Handle_2<String> {
        if is_number(object.deref_object()) {
            return Handle_2::from_handle(isolate.factory().number_string_2());
        }
        if heap_object::is_oddball(object.deref_object()) {
            return handle(cast::<Oddball, Self, _, Tagged<Oddball>>(object.deref_object()).type_of(), isolate);
        }
        if is_undetectable(object.deref_object()) {
            return Handle_2::from_handle(isolate.factory().undefined_string());
        }
        if is_string(object.deref_object()) {
            return Handle_2::from_handle(isolate.factory().string_string_2());
        }
        if is_symbol(object.deref_object()) {
            return Handle_2::from_handle(isolate.factory().symbol_string_2());
        }
        if is_bigint(object.deref_object()) {
            return Handle_2::from_handle(isolate.factory().bigint_string_2());
        }
        if is_callable(object.deref_object()) {
            return Handle_2::from_handle(isolate.factory().function_string_2());
        }
        Handle_2::from_handle(isolate.factory().object_string_2())
    }

    /// ES6 section 12.7 Additive Operators
    pub unsafe fn add(isolate: Ptr<Isolate>, mut lhs: Handle<Self>, mut rhs: Handle<Self>) -> MaybeDirectHandle<Self> {
        if is_number(lhs.deref_object()) && is_number(rhs.deref_object()) {
            return MaybeDirectHandle::from_handle_number(isolate.factory().new_number_young(
                Self::number_value(cast::<Number, Self, _, _>(lhs.deref_object()))
                    + Self::number_value(cast::<Number, Self, _, _>(rhs.deref_object())),
            ));
        } else if is_string(lhs.deref_object()) && is_string(rhs.deref_object()) {
            return MaybeDirectHandle::from_maybe_handle_2(isolate.factory().new_cons_string_left_handle(
                cast::<String, Self, _, _>(lhs),
                cast::<String, Self, _, _>(rhs),
                AllocationType::Young,
            ));
        }
        if !Self::to_primitive_object_handle(isolate, lhs, ToPrimitiveHint::Default).to_2(lhs.p()) {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if !Self::to_primitive_object_handle(isolate, rhs, ToPrimitiveHint::Default).to_2(rhs.p()) {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if is_string(lhs.deref_object()) || is_string(rhs.deref_object()) {
            if !Self::to_string_object_handle(isolate, rhs).to_3::<_, Handle_2<String>>(rhs.p()) {
                rt::dcheck!(isolate.has_exception());
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if !Self::to_string_object_handle(isolate, lhs).to_3::<_, Handle_2<String>>(lhs.p()) {
                rt::dcheck!(isolate.has_exception());
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeDirectHandle::from_maybe_handle_2(isolate.factory().new_cons_string_left_handle(
                cast::<String, Self, _, _>(lhs),
                cast::<String, Self, _, _>(rhs),
                AllocationType::Young,
            ));
        }
        let mut lhs_number = DirectHandle::<Number, Handle<Number>>::new();
        let mut rhs_number = DirectHandle::<Number, Handle<Number>>::new();
        assign_return_on_exception_2!(rhs_number.p(), Self::to_number_object_handle(isolate, rhs));
        assign_return_on_exception_2!(lhs_number.p(), Self::to_number_object_handle(isolate, lhs));
        MaybeDirectHandle::from_handle_number(
            isolate
                .factory()
                .new_number_young(Self::number_value(lhs_number.deref()) + Self::number_value(rhs_number.deref())),
        )
    }

    /// ES6 section 7.3.19 OrdinaryHasInstance (C, O).
    pub unsafe fn ordinary_has_instance(
        isolate: Ptr<Isolate>,
        callable: DirectHandle<JSAny, Handle<JSAny>>,
        object: DirectHandle<JSAny, Handle<JSAny>>,
    ) -> MaybeHandle<Self> {
        // The {callable} must have a [[Call]] internal method.
        if !is_callable(callable.deref().base) {
            return MaybeHandle::from_handle(isolate.factory().false_value());
        }
        // Check if {callable} is a bound function, and if so retrieve its
        // [[BoundTargetFunction]] and use that instead of {callable}.
        if is_js_bound_function(callable.deref().base) {
            // Since there is a mutual recursion here, we might run out of stack
            // space for long chains of bound functions.
            stack_check!(isolate, MaybeHandle::<Self>::new());
            let bound_callable = DirectHandle::with_object_tagged(
                cast::<JSBoundFunction, JSAny, _, DirectHandle<JSBoundFunction>>(callable).bound_target_function(),
                isolate,
            );
            return Self::instance_of(isolate, object, DirectHandle::from_direct_handle_js_callable(bound_callable));
        }
        // If {object} is not a receiver, return false.
        if !is_js_receiver(object.deref().base) {
            return MaybeHandle::from_handle(isolate.factory().false_value());
        }
        // Get the "prototype" of {callable}; raise an error if it's not a receiver.
        let mut prototype = DirectHandle::<Self, Handle<Self>>::new();
        if !Self::get_property_isolate(
            isolate,
            callable,
            DirectHandle::from_handle_internalized_string(isolate.factory().prototype_string()),
        )
        .to_direct_handle(prototype.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if !is_js_receiver(prototype.deref_object()) {
            throw_new_error_4!(
                isolate,
                new_type_error_with_args_object_direct_handle(MessageTemplate::InstanceofNonobjectProto, prototype)
            );
        }
        // Return whether or not {prototype} is in the prototype chain of {object}.
        let result = JSReceiver::has_in_prototype_chain(isolate, cast::<JSReceiver, JSAny, _, _>(object), prototype);
        if result.is_nothing() {
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle(isolate.factory().to_boolean(result.from_just()))
    }

    /// ES6 section 12.10.4 Runtime Semantics: InstanceofOperator(O, C)
    pub unsafe fn instance_of(
        isolate: Ptr<Isolate>,
        object: DirectHandle<JSAny, Handle<JSAny>>,
        callable: DirectHandle<JSAny, Handle<JSAny>>,
    ) -> MaybeHandle<Self> {
        // The {callable} must be a receiver.
        if !is_js_receiver(callable.deref().base) {
            throw_new_error_2!(isolate, new_type_error(MessageTemplate::NonObjectInInstanceOfCheck));
        }
        // Lookup the @@hasInstance method on {callable}.
        let mut inst_of_handler = DirectHandle::<Self, Handle<Self>>::new();
        if !Self::get_method(
            isolate,
            cast::<JSReceiver, JSAny, _, _>(callable),
            DirectHandle::from_handle_symbol(isolate.factory().has_instance_symbol()),
        )
        .to_direct_handle_ptr(inst_of_handler.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if !is_undefined_object(inst_of_handler.deref_object()) {
            // Call the {inst_of_handler} on the {callable}.
            let mut result = DirectHandle::<Self, Handle<Self>>::new();
            let mut args: [DirectHandle<Self, Handle<Self>>; 1] =
                [DirectHandle::<Self, Handle<Self>>::from_direct_handle_js_any(object)];
            if !Execution::call(
                isolate,
                inst_of_handler,
                DirectHandle::from_direct_handle_js_any(callable),
                vector_of_2(args.p()).to_vector(),
            )
            .to_direct_handle(result.p())
            {
                rt::dcheck!(isolate.has_exception());
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeHandle::from_handle(
                isolate.factory().to_boolean(Self::boolean_value(result.deref_object(), isolate)),
            );
        }
        // The {callable} must have a [[Call]] internal method.
        if !is_callable(callable.deref().base) {
            throw_new_error_2!(isolate, new_type_error(MessageTemplate::NonCallableInInstanceOfCheck));
        }
        // Fall back to ordinary_has_instance with {callable} and {object}.
        let mut result = Handle::<Self>::new();
        if !Self::ordinary_has_instance(isolate, callable, object).to_2(result.p()) {
            rt::dcheck!(isolate.has_exception());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeHandle::from_handle_2(result)
    }

    /// ES6 section 7.3.9 GetMethod
    pub unsafe fn get_method(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<JSReceiver>,
        name: DirectHandle<Name>,
    ) -> MaybeDirectHandle<Self> {
        let mut func = Handle::<Self>::new();
        if !JSReceiver::get_property(isolate, receiver, name).to_2(func.p()) {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if is_null_or_undefined(func.deref_object()) {
            return MaybeDirectHandle::from_handle::<Undefined, _>(isolate.factory().undefined_value());
        }
        if !is_callable(func.deref_object()) {
            throw_new_error!(
                isolate,
                new_type_error_with_3_args_object_handle(MessageTemplate::PropertyNotFunction, func, name, receiver)
            );
        }
        MaybeDirectHandle::from_handle::<Self, _>(func)
    }
}

pub unsafe fn create_list_from_array_like_fast_path(
    isolate: Ptr<Isolate>,
    object: DirectHandle<Object, Handle<Object>>,
    element_types: ElementTypes,
) -> MaybeDirectHandle<FixedArray> {
    if matches!(element_types, ElementTypes::All) {
        if is_js_array(object.deref_object()) {
            let array = cast::<JSArray, Object, _, DirectHandle<JSArray>>(object);
            let mut length: u32 = 0;
            if !array.has_array_prototype(isolate)
                || !Object::to_uint32(array.length().base, length.p())
                || !array.has_fast_elements()
                || !JSObject::prototype_has_no_elements(isolate, Tagged::from_tagged(array.deref()))
            {
                return MaybeDirectHandle::new();
            }
            return MaybeDirectHandle::from_handle::<FixedArray, _>(
                array.get_elements_accessor().create_list_from_array_like(
                    isolate,
                    DirectHandle::from_direct_handle_js_array(array),
                    length,
                ),
            );
        } else if is_js_typed_array(object.deref_object()) {
            let array = cast::<JSTypedArray, Object, _, DirectHandle<JSTypedArray>>(object);
            let mut length = array.get_length();
            if array.is_detached_or_out_of_bounds() || length > FixedArray::MAX_LENGTH as usize {
                return MaybeDirectHandle::new();
            }
            const { assert!(FixedArray::MAX_LENGTH <= u32::MAX) };
            return MaybeDirectHandle::from_handle::<FixedArray, _>(
                array.get_elements_accessor().create_list_from_array_like(
                    isolate,
                    DirectHandle::from_direct_handle_js_typed_array(array),
                    length as u32,
                ),
            );
        }
    }
    MaybeDirectHandle::new()
}

impl Object {
    /// ES6 section 7.3.17 CreateListFromArrayLike
    pub unsafe fn create_list_from_array_like(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self, Handle<Self>>,
        element_types: ElementTypes,
    ) -> MaybeDirectHandle<FixedArray> {
        // Fast-path for JSArray and JSTypedArray.
        let fast_result = create_list_from_array_like_fast_path(isolate, object, element_types);
        if !fast_result.is_null() {
            return fast_result;
        }
        // 1. ReturnIfAbrupt(object).
        // 2. (default elementTypes -- not applicable.)
        // 3. If Type(obj) is not Object, throw a TypeError exception.
        if !is_js_receiver(object.deref_object()) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::CalledOnNonObject,
                    isolate
                        .factory()
                        .new_string_from_ascii_checked(c"CreateListFromArrayLike".p(), AllocationType::Young)
                )
            );
        }
        // 4. Let len be ? ToLength(? Get(obj, "length")).
        let receiver = cast::<JSReceiver, Self, _, DirectHandle<JSReceiver>>(object);
        let mut raw_length_number = DirectHandle::<Self, Handle<Self>>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_6!(raw_length_number.p(), Self::get_length_from_array_like(isolate, receiver));
        let mut len: u32 = 0;
        if !Self::to_uint32(raw_length_number.deref_object(), len.p()) || len > FixedArray::MAX_LENGTH {
            throw_new_error!(isolate, new_range_error(MessageTemplate::InvalidArrayLength));
        }
        // 5. Let list be an empty List.
        let list = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            len,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        // 6. Let index be 0.
        // 7. Repeat while index < len:
        let mut index: u32 = 0;
        while index < len {
            // 7a. Let indexName be ToString(index).
            // 7b. Let next be ? Get(obj, indexName).
            let mut next = DirectHandle::<Self, Handle<Self>>::new();
            assign_return_on_exception_2!(next.p(), JSReceiver::get_element(isolate, receiver, index));
            match element_types {
                ElementTypes::All => {
                    // Nothing to do.
                }
                ElementTypes::StringAndSymbol => {
                    // 7c. If Type(next) is not an element of elementTypes, throw a
                    //     type_error exception.
                    if !is_name(next.deref_object()) {
                        throw_new_error!(
                            isolate,
                            new_type_error_with_args_object_direct_handle(MessageTemplate::NotPropertyName, next)
                        );
                    }
                    // 7d. Append next as the last element of list.
                    // Internalize on the fly so we can use pointer identity later.
                    next = DirectHandle::<Self, Handle<Self>>::from_direct_handle_name(
                        isolate.factory().internalize_name_name_2(cast::<Name, Self, _, _>(next)),
                    );
                }
            }
            list.set_value(index, next.deref_object(), DEFAULT_MODE);
            // 7e. Set index to index + 1. (See loop header.)
            index += 1;
        }
        // 8. Return list.
        MaybeDirectHandle::from_direct_handle(list)
    }

    /// Get length property and apply to_length.
    pub unsafe fn get_length_from_array_like(
        isolate: Ptr<Isolate>,
        object: DirectHandle<JSReceiver>,
    ) -> MaybeDirectHandle<Self> {
        let mut val = DirectHandle::<Self, Handle<Self>>::new();
        let key = <DirectHandle<Name>>::from_handle_internalized_string(isolate.factory().length_string());
        assign_return_on_exception_2!(val.p(), JSReceiver::get_property(isolate, object, key));
        MaybeDirectHandle::from_maybe_handle(Self::to_length(isolate, val))
    }

    pub unsafe fn instantiate_if_lazy_closure(
        it: Ptr<LookupIterator>,
        value: DirectHandle<Self, Handle<Self>>,
    ) -> MaybeHandle<Self> {
        let mut shared = <DirectHandle<SharedFunctionInfo>>::new();
        if try_cast_direct_handle::<
            _,
            _,
            _,
            _,
            TaggedObject,
            CastTraitsImpl<SharedFunctionInfo>,
            CastTraitsSharedFunctionInfo,
            CastTraitsSharedFunctionInfo,
            (),
            _,
            _,
        >(value, shared.p())
        {
            let holder = it.get_holder::<JSObject, Handle_2<JSObject>>();
            // DCHECK(holder->map()->is_prototype_map());
            let mut closure_info = <Tagged<PrototypeSharedClosureInfo>>::new();
            if holder.map().try_get_prototype_shared_closure_info(closure_info.p()) {
                let current_slot = shared.feedback_slot() as i32;
                let feedback_cell = <DirectHandle<FeedbackCell>>::with_object(
                    closure_info.closure_feedback_cell_array().get(current_slot as u32),
                    it.isolate(),
                );
                let val: Handle_2<JSFunction> = {
                    rt::local!(
                        t = JSFunctionBuilder::construct(
                            it.isolate(),
                            shared,
                            DirectHandle::make(closure_info.context(), it.isolate())
                        )
                    );
                    t.set_feedback_cell(feedback_cell).set_allocation_type(AllocationType::Young).build()
                };
                rt::local!(
                    it2 = LookupIterator::construct(
                        it.isolate(),
                        DirectHandle::from_direct_handle_js_object(holder),
                        it.get_name(),
                        LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                    )
                );
                rt::dcheck!(matches!(it2.state(), LookupIteratorState::DATA));
                let result = Self::set_property(
                    it2,
                    DirectHandle::from_handle_js_function(val),
                    StoreOrigin::Named,
                    nothing::<ShouldThrow>(),
                )
                .to_checked();
                // This store must not throw and must not fail.
                rt::check!(result, v8_fatal, c"result");
                return MaybeHandle::from_handle(val);
            } else {
                // If there is still and SFI stored as property at this stage,
                // there should be a closure info for it.
                unreachable!();
            }
        }
        MaybeHandle::new()
    }

    pub unsafe fn get_property(it: Ptr<LookupIterator>, is_global_reference: bool) -> MaybeHandle<Self> {
        loop {
            'next: {
                match it.state() {
                    LookupIteratorState::TRANSITION => {
                        unreachable!();
                    }
                    LookupIteratorState::JSPROXY => {
                        let mut was_found = false;
                        let mut receiver = it.get_receiver();
                        // In case of global IC, the receiver is the global object. Replace by
                        // the global proxy.
                        if is_js_global_object(receiver.deref().base) {
                            receiver = DirectHandle::<JSAny, Handle<JSAny>>::from_direct_handle_js_global_proxy(
                                direct_handle_tagged(
                                    cast::<JSGlobalObject, JSAny, _, Tagged<JSGlobalObject>>(receiver.deref())
                                        .global_proxy(),
                                    it.isolate(),
                                ),
                            );
                        }
                        if is_global_reference {
                            let maybe = JSProxy::has_property(
                                it.isolate(),
                                it.get_holder::<JSProxy, Handle_2<JSProxy>>(),
                                it.get_name(),
                            );
                            if maybe.is_nothing() {
                                return MaybeHandle::new();
                            }
                            if !maybe.from_just() {
                                it.not_found();
                                return MaybeHandle::from_handle(it.isolate().factory().undefined_value());
                            }
                        }
                        let mut result = JSProxy::get_property(
                            it.isolate(),
                            it.get_holder::<JSProxy, Handle_2<JSProxy>>(),
                            it.get_name(),
                            receiver,
                            was_found.p(),
                        );
                        if !was_found && !is_global_reference {
                            it.not_found();
                        }
                        return MaybeHandle::from_maybe_handle(result);
                    }
                    LookupIteratorState::WASM_OBJECT => {
                        // Continue to the prototype, if present.
                    }
                    LookupIteratorState::INTERCEPTOR => {
                        let mut done = false;
                        let mut result = Handle::<JSAny>::new();
                        if !JSObject::get_property_with_interceptor(it, done.p()).to_2(result.p()) {
                            rt::dcheck!(it.isolate().has_exception());
                            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                        }
                        if done {
                            return MaybeHandle::<Self>::from_handle_js_any(result);
                        }
                    }
                    LookupIteratorState::ACCESS_CHECK => {
                        if it.has_access() {
                            break 'next;
                        }
                        return MaybeHandle::from_maybe_handle(JSObject::get_property_with_failed_access_check(it));
                    }
                    LookupIteratorState::MODULE_NAMESPACE => {
                        if JSDeferredModuleNamespace::triggers_evaluation(it) {
                            let isolate = it.isolate();
                            JSDeferredModuleNamespace::evaluate_module_sync(
                                isolate,
                                it.get_holder::<JSDeferredModuleNamespace, Handle_2<JSDeferredModuleNamespace>>(),
                            );
                            return_exception_if_exception!(isolate);
                        }
                        JSModuleNamespace::maybe_count_missing_default_with_star_export(it);
                    }
                    LookupIteratorState::ACCESSOR => {
                        return MaybeHandle::from_maybe_handle(Self::get_property_with_accessor(it));
                    }
                    LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => {
                        return MaybeHandle::from_handle(it.isolate().factory().undefined_value());
                    }
                    LookupIteratorState::DATA => {
                        if !V8_FLAGS.proto_assign_seq_lazy_func_opt.to_value() {
                            return MaybeHandle::from_handle_2(LookupIterator::get_data_value(
                                it.raw(),
                                AllowAllocation::new(true),
                            ));
                        } else {
                            let value = DirectHandle::<Self, Handle<Self>>::from_handle(
                                LookupIterator::get_data_value(it.raw(), AllowAllocation::new(true)),
                            );
                            let ret_ = Self::instantiate_if_lazy_closure(it, value);
                            if !ret_.is_empty() {
                                return ret_;
                            }
                            return MaybeHandle::from_handle_2(indirect_handle_with_isolate(value, it.isolate()));
                        }
                    }
                    LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                        return MaybeHandle::from_handle_2(it.get_string_property_value(AllowAllocation::new(true)));
                    }
                    LookupIteratorState::NOT_FOUND => {
                        if it.is_any_private_name() {
                            let private_symbol = cast::<Symbol, Name, _, DirectHandle<Symbol>>(it.name());
                            let name_string = <DirectHandle<String>>::with_object(
                                cast::<String, Union<String, Undefined>, _, Tagged<String>>(
                                    private_symbol.description(),
                                ),
                                it.isolate(),
                            );
                            if private_symbol.is_private_brand() {
                                let class_name: DirectHandle<String> = if name_string.length() == 0 {
                                    <DirectHandle<String>>::from_handle_internalized_string(
                                        it.isolate().factory().anonymous_string(),
                                    )
                                } else {
                                    name_string
                                };
                                let isolate = it.isolate();
                                isolate.throw(
                                    TaggedObject::from_tagged_impl(
                                        isolate
                                            .factory()
                                            .new_type_error_with_args_string_direct_handle(
                                                MessageTemplate::InvalidPrivateBrandInstance,
                                                class_name,
                                            )
                                            .deref()
                                            .base
                                            .base,
                                    ),
                                    Ptr::null(),
                                    false,
                                );
                                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                            }
                            let isolate = it.isolate();
                            isolate.throw(
                                TaggedObject::from_tagged_impl(
                                    isolate
                                        .factory()
                                        .new_type_error_with_args_string_direct_handle(
                                            MessageTemplate::InvalidPrivateMemberRead,
                                            name_string,
                                        )
                                        .deref()
                                        .base
                                        .base,
                                ),
                                Ptr::null(),
                                false,
                            );
                            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                        }
                        return MaybeHandle::from_handle(it.isolate().factory().undefined_value());
                    }
                }
            }
            it.next();
        }
    }
}

impl JSProxy {
    /// ES6 9.5.8
    pub unsafe fn get_property(
        isolate: Ptr<Isolate>,
        proxy: DirectHandle<Self>,
        name: DirectHandle<Name>,
        receiver: DirectHandle<JSAny, Handle<JSAny>>,
        was_found: Ptr<bool>,
    ) -> MaybeHandle<JSAny> {
        *was_found.m() = true;
        // DCHECK(!name->is_any_private());
        stack_check!(isolate, MaybeHandle::<JSAny>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE));
        let trap_name = <DirectHandle<Name>>::from_handle_internalized_string(isolate.factory().get_string());
        // 1. Assert: IsPropertyKey(P) is true.
        // 2. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler = DirectHandle::with_object_tagged(proxy.handler(), isolate);
        // 3. If handler is null, throw a TypeError exception.
        // 4. Assert: Type(handler) is Object.
        if proxy.is_revoked() {
            throw_new_error_4!(
                isolate,
                new_type_error_with_args_name_direct_handle(MessageTemplate::ProxyRevoked, trap_name)
            );
        }
        // 5. Let target be the value of the [[ProxyTarget]] internal slot of O.
        let target = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(proxy.target()),
            isolate,
        );
        // 6. Let trap be ? GetMethod(handler, "get").
        let mut trap = DirectHandle::<Object, Handle<Object>>::new();
        if !Object::get_method(isolate, cast::<JSReceiver, JSPrototype, _, _>(handler), trap_name)
            .to_direct_handle_ptr(trap.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 7. If trap is undefined, then
        if is_undefined_object(trap.deref_object()) {
            // 7.a Return target.[[Get]](P, Receiver).
            rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
            rt::local!(
                it = LookupIterator::construct_with_key_and_lookup_start_object(
                    isolate,
                    receiver,
                    *key,
                    DirectHandle::from_direct_handle_js_receiver(target),
                    LookupIteratorConfiguration::DEFAULT
                )
            );
            let result = cast::<JSAny, Object, _, MaybeHandle<JSAny>>(Object::get_property(it, false));
            *was_found.m() = it.is_found();
            return result;
        }
        // 8. Let trapResult be ? Call(trap, handler, «target, P, Receiver»).
        let mut trap_result = Handle::<Object>::new();
        let mut args: [DirectHandle<Object, Handle<Object>>; 3] = [
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(target),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(name),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(receiver),
        ];
        if !Execution::call(
            isolate,
            trap,
            DirectHandle::from_direct_handle_js_prototype(handler),
            vector_of_2(args.p()).to_vector(),
        )
        .to_2(trap_result.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let result = Self::check_get_set_trap_result(
            isolate,
            name,
            target,
            DirectHandle::from_handle(trap_result),
            AccessKind::Get,
        );
        if result.is_null() {
            return MaybeHandle::new();
        }
        // 11. Return trap_result
        MaybeHandle::from_handle_2(cast::<JSAny, Object, _, Handle<JSAny>>(trap_result))
    }

    pub unsafe fn check_get_set_trap_result(
        isolate: Ptr<Isolate>,
        name: DirectHandle<Name>,
        target: DirectHandle<JSReceiver>,
        trap_result: DirectHandle<Object, Handle<Object>>,
        access_kind: AccessKind,
    ) -> MaybeDirectHandle<JSAny> {
        // 9. Let targetDesc be ? target.[[GetOwnProperty]](P).
        let mut target_desc = PropertyDescriptor::new();
        let target_found = JSReceiver::get_own_property_descriptor_isolate(
            isolate,
            target,
            DirectHandle::from_direct_handle_name(name),
            target_desc.p(),
        );
        maybe_return_null!(target_found);
        // 10. If targetDesc is not undefined, then
        if target_found.from_just() {
            // 10.a. If is_data_descriptor(targetDesc) and targetDesc.[[Configurable]] is
            //       false and targetDesc.[[Writable]] is false, then
            // 10.a.i. If SameValue(trapResult, targetDesc.[[Value]]) is false,
            //        throw a type_error exception.
            let mut inconsistent = PropertyDescriptor::is_data_descriptor(target_desc.p())
                && !target_desc.configurable()
                && !target_desc.writable()
                && !Object::same_value(trap_result.deref_object(), target_desc.value().deref().base);
            if inconsistent {
                if matches!(access_kind, AccessKind::Get) {
                    throw_new_error!(
                        isolate,
                        new_type_error_with_3_args_name_object(
                            MessageTemplate::ProxyGetNonConfigurableData,
                            name,
                            target_desc.value(),
                            trap_result
                        )
                    );
                } else {
                    isolate.throw(
                        TaggedObject::from_tagged_impl(
                            isolate
                                .factory()
                                .new_type_error_with_args_name_direct_handle(MessageTemplate::ProxySetFrozenData, name)
                                .deref()
                                .base
                                .base,
                        ),
                        Ptr::null(),
                        false,
                    );
                    return MaybeDirectHandle::new();
                }
            }
            // 10.b. If is_accessor_descriptor(targetDesc) and targetDesc.[[Configurable]]
            //       is false and targetDesc.[[Get]] is undefined, then
            // 10.b.i. If trapResult is not undefined, throw a type_error exception.
            if matches!(access_kind, AccessKind::Get) {
                inconsistent = PropertyDescriptor::is_accessor_descriptor(target_desc.p())
                    && !target_desc.configurable()
                    && is_undefined_object(target_desc.get().deref().base)
                    && !is_undefined_object(trap_result.deref_object());
            } else {
                inconsistent = PropertyDescriptor::is_accessor_descriptor(target_desc.p())
                    && !target_desc.configurable()
                    && is_undefined_object(target_desc.set().deref().base);
            }
            if inconsistent {
                if matches!(access_kind, AccessKind::Get) {
                    throw_new_error!(
                        isolate,
                        new_type_error_with_2_args_object_direct_handle_name(
                            MessageTemplate::ProxyGetNonConfigurableAccessor,
                            name,
                            trap_result
                        )
                    );
                } else {
                    isolate.throw(
                        TaggedObject::from_tagged_impl(
                            isolate
                                .factory()
                                .new_type_error_with_args_name_direct_handle(
                                    MessageTemplate::ProxySetFrozenAccessor,
                                    name,
                                )
                                .deref()
                                .base
                                .base,
                        ),
                        Ptr::null(),
                        false,
                    );
                    return MaybeDirectHandle::new();
                }
            }
        }
        MaybeDirectHandle::from_direct_handle_2(cast::<JSAny, Object, _, DirectHandle<JSAny, Handle<JSAny>>>(
            trap_result,
        ))
    }
}

impl Object {
    pub unsafe fn to_int32_object(obj: TaggedObject, value: Ptr<i32>) -> bool {
        if is_smi_object(obj) {
            *value.m() = Smi::to_int(obj);
            return true;
        }
        if is_heap_number(obj) {
            let num = cast::<HeapNumber, Self, _, Tagged<HeapNumber>>(obj).value();
            // Check range before conversion to avoid undefined behavior.
            if num >= MIN_INT as f64 && num <= MAX_INT as f64 && fast_i2_d(fast_d2_i(num)) == num {
                *value.m() = fast_d2_i(num);
                return true;
            }
        }
        false
    }
}

impl JSProxy {
    /// ES6 9.5.1
    pub unsafe fn get_prototype(proxy: DirectHandle<Self>) -> MaybeDirectHandle<JSPrototype> {
        let isolate = Isolate::Current();
        let trap_name =
            <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().get_prototype_of_string());
        stack_check!(isolate, MaybeDirectHandle::<JSPrototype>::new());
        // 1. Let handler be the value of the [[ProxyHandler]] internal slot.
        // 2. If handler is null, throw a TypeError exception.
        // 3. Assert: Type(handler) is Object.
        // 4. Let target be the value of the [[ProxyTarget]] internal slot.
        if proxy.is_revoked() {
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_direct_handle(MessageTemplate::ProxyRevoked, trap_name)
            );
        }
        let target = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(proxy.target()),
            isolate,
        );
        let handler = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(proxy.handler()),
            isolate,
        );
        // 5. Let trap be ? GetMethod(handler, "getPrototypeOf").
        let mut trap = DirectHandle::<Object, Handle<Object>>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_6!(
            trap.p(),
            Object::get_method(isolate, handler, DirectHandle::from_direct_handle(trap_name))
        );
        // 6. If trap is undefined, then return target.[[GetPrototypeOf]]().
        if is_undefined_object(trap.deref_object()) {
            return JSReceiver::get_prototype(isolate, target);
        }
        // 7. Let handlerProto be ? Call(trap, handler, «target»).
        let mut args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(target)];
        let mut handler_proto_result = DirectHandle::<Object, Handle<Object>>::new();
        assign_return_on_exception_2!(
            handler_proto_result.p(),
            Execution::call(
                isolate,
                trap,
                DirectHandle::from_direct_handle_js_receiver(handler),
                vector_of_2(args.p()).to_vector()
            )
        );
        // 8. If Type(handlerProto) is neither Object nor Null, throw a TypeError.
        let mut handler_proto = DirectHandle::<JSPrototype, Handle<JSPrototype>>::new();
        if !try_cast_direct_handle::<
            _,
            _,
            _,
            _,
            TaggedObject,
            CastTraitsImplUnion<JSPrototype>,
            (),
            CastTraitsImpl<JSReceiver>,
            CastTraitsJSReceiver,
            CastTraitsImpl<Null>,
            CastTraitsNull,
        >(handler_proto_result, handler_proto.p())
        {
            throw_new_error!(isolate, new_type_error(MessageTemplate::ProxyGetPrototypeOfInvalid));
        }
        // 9. Let extensibleTarget be ? IsExtensible(target).
        let is_extensible = JSReceiver::is_extensible(isolate, target);
        maybe_return!(is_extensible, MaybeDirectHandle::<JSPrototype>::new());
        // 10. If extensibleTarget is true, return handlerProto.
        if is_extensible.from_just() {
            return MaybeDirectHandle::from_direct_handle_2(handler_proto);
        }
        // 11. Let targetProto be ? target.[[GetPrototypeOf]]().
        let mut target_proto = DirectHandle::<JSPrototype, Handle<JSPrototype>>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_6!(target_proto.p(), JSReceiver::get_prototype(isolate, target));
        // 12. If SameValue(handlerProto, targetProto) is false, throw a TypeError.
        if !Object::same_value(
            TaggedObject::from_tagged_impl(handler_proto.deref_2().base.base),
            TaggedObject::from_tagged_impl(target_proto.deref_2().base.base),
        ) {
            throw_new_error!(isolate, new_type_error(MessageTemplate::ProxyGetPrototypeOfNonExtensible));
        }
        // 13. Return handlerProto.
        MaybeDirectHandle::from_direct_handle_2(handler_proto)
    }
}

impl Object {
    pub unsafe fn get_property_with_accessor_with_info(
        it: Ptr<LookupIterator>,
        info: DirectHandle<AccessorInfo>,
    ) -> MaybeHandle<JSAny> {
        let isolate = it.isolate();
        let name = it.get_name();
        if !info.has_getter(isolate) {
            return MaybeHandle::from_handle(isolate.factory().undefined_value());
        }
        rt::object!(args = PropertyCallbackArguments::construct(isolate, it.get_holder_for_api()));
        let result = args.call_accessor_getter(isolate, info, name);
        return_exception_if_exception!(isolate);
        let reboxed_result = Handle::with_object(result.deref(), isolate);
        if info.replace_on_access() {
            return_on_exception_2!(Accessors::replace_accessor_with_data_property(
                isolate,
                args.holder(),
                name,
                DirectHandle::from_direct_handle_js_any(result)
            ));
        }
        MaybeHandle::from_handle_2(reboxed_result)
    }

    pub unsafe fn get_property_with_accessor(it: Ptr<LookupIterator>) -> MaybeHandle<JSAny> {
        let isolate = it.isolate();
        let structure = LookupIterator::get_accessors(it.raw());
        // We should never get here to initialize a const with the hole value since a
        // const declaration would conflict with the getter.
        rt::dcheck!(!is_foreign(structure.deref_object()));
        // API style callbacks.
        if is_accessor_info(structure.deref_object()) {
            return Self::get_property_with_accessor_with_info(it, cast::<AccessorInfo, Self, _, _>(structure));
        }
        let accessor_pair = cast::<AccessorPair, Self, _, DirectHandle<AccessorPair>>(structure);
        // AccessorPair with 'cached' private property.
        if it.try_lookup_cached_property_with_accessor(accessor_pair) {
            return cast::<JSAny, Self, _, _>(Self::get_property(it, false));
        }
        // Regular accessor.
        let getter = DirectHandle::<Self, Handle<Self>>::with_object_object(accessor_pair.getter(), isolate);
        let mut receiver = it.get_receiver();
        // In case of global IC, the receiver is the global object. Replace by the
        // global proxy.
        if is_js_global_object(receiver.deref().base) {
            receiver = DirectHandle::<JSAny, Handle<JSAny>>::from_direct_handle_js_global_proxy(direct_handle_tagged(
                cast::<JSGlobalObject, JSAny, _, Tagged<JSGlobalObject>>(receiver.deref()).global_proxy(),
                isolate,
            ));
        }
        if is_function_template_info(getter.deref_object()) {
            let holder = it.get_holder::<JSObject, Handle_2<JSObject>>();
            rt::object!(
                save = SaveAndSwitchContext::construct(
                    isolate,
                    Tagged::from_tagged(*Ptr::to(&mut holder.get_creation_context()).value_move())
                )
            );
            return cast::<JSAny, Self, _, _>(Builtins::invoke_api_function(
                isolate,
                false,
                cast::<FunctionTemplateInfo, Self, _, _>(getter),
                DirectHandle::from_direct_handle_js_any(receiver),
                Vector::new(),
                DirectHandle::from_handle_undefined(isolate.factory().undefined_value()),
                SideEffectType::HasSideEffect,
            ));
        } else if is_callable(getter.deref_object()) {
            // TODO(rossberg): nicer would be to cast to some JSCallable here...
            return Self::get_property_with_defined_getter(receiver, cast::<JSReceiver, Self, _, _>(getter));
        }
        // Getter is not a function.
        MaybeHandle::from_handle(isolate.factory().undefined_value())
    }

    pub unsafe fn set_property_with_accessor(
        it: Ptr<LookupIterator>,
        info: DirectHandle<AccessorInfo>,
        value: DirectHandle<Self, Handle<Self>>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        let isolate = it.isolate();
        let name = it.get_name();
        if !info.has_setter(isolate) {
            // TODO(verwaest): We should not get here anymore once all AccessorInfos
            // are marked as special_data_property. They cannot both be writable and
            // not have a setter.
            return just(true);
        }
        rt::object!(
            args =
                PropertyCallbackArguments::construct_with_should_throw(isolate, it.get_holder_for_api(), should_throw)
        );
        let result = args.call_accessor_setter(isolate, info, name, value);
        if isolate.has_exception() {
            return nothing::<bool>();
        }
        if !result {
            // Make sure type_error is thrown if necessary in case the callback
            // failed to set the property.
            return_failure!(
                isolate,
                get_should_throw(isolate, should_throw),
                new_type_error_with_2_args_js_object_direct_handle(
                    MessageTemplate::StrictCannotSetProperty,
                    it.get_name(),
                    args.holder()
                )
            );
        }
        just_copy(result)
    }

    pub unsafe fn set_property_with_accessor_object(
        it: Ptr<LookupIterator>,
        structure: DirectHandle<Self, Handle<Self>>,
        value: DirectHandle<Self, Handle<Self>>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        let isolate = it.isolate();
        // We should never get here to initialize a const with the hole value since a
        // const declaration would conflict with the setter.
        rt::dcheck!(!is_foreign(structure.deref_object()));
        // API style callbacks.
        if is_accessor_info(structure.deref_object()) {
            return Self::set_property_with_accessor(
                it,
                cast::<AccessorInfo, Self, _, _>(structure),
                value,
                should_throw,
            );
        }
        // Regular accessor.
        let setter = DirectHandle::<Self, Handle<Self>>::with_object_object(
            cast::<AccessorPair, Self, _, Tagged<AccessorPair>>(structure.deref_object()).setter(),
            isolate,
        );
        let mut receiver = it.get_receiver();
        // In case of global IC, the receiver is the global object. Replace by the
        // global proxy.
        if is_js_global_object(receiver.deref().base) {
            receiver = DirectHandle::<JSAny, Handle<JSAny>>::from_direct_handle_js_global_proxy(direct_handle_tagged(
                cast::<JSGlobalObject, JSAny, _, Tagged<JSGlobalObject>>(receiver.deref()).global_proxy(),
                isolate,
            ));
        }
        if is_function_template_info(setter.deref_object()) {
            let holder = it.get_holder::<JSObject, Handle_2<JSObject>>();
            rt::object!(
                save = SaveAndSwitchContext::construct(
                    isolate,
                    Tagged::from_tagged(*Ptr::to(&mut holder.get_creation_context()).value_move())
                )
            );
            let mut args: [DirectHandle<Self, Handle<Self>>; 1] = [value];
            if Builtins::invoke_api_function(
                isolate,
                false,
                cast::<FunctionTemplateInfo, Self, _, _>(setter),
                DirectHandle::from_direct_handle_js_any(receiver),
                vector_of_2(args.p()).to_vector(),
                DirectHandle::from_handle_undefined(isolate.factory().undefined_value()),
                SideEffectType::HasSideEffect,
            )
            .is_empty()
            {
                return nothing::<bool>();
            }
            return just(true);
        } else if is_callable(setter.deref_object()) {
            // TODO(rossberg): nicer would be to cast to some JSCallable here...
            return Self::set_property_with_defined_setter(
                receiver,
                cast::<JSReceiver, Self, _, _>(setter),
                value,
                should_throw,
            );
        }
        return_failure!(
            isolate,
            get_should_throw(isolate, should_throw),
            new_type_error_with_2_args_js_object_direct_handle(
                MessageTemplate::NoSetterInCallback,
                it.get_name(),
                it.get_holder::<JSObject, Handle_2<JSObject>>()
            )
        );
    }

    pub unsafe fn get_property_with_defined_getter(
        receiver: DirectHandle<JSAny, Handle<JSAny>>,
        getter: DirectHandle<JSReceiver>,
    ) -> MaybeHandle<JSAny> {
        let isolate = Isolate::Current();
        // Platforms with simulators like arm/arm64 expose a funny issue. If the
        // simulator has a separate JS stack pointer from the C++ stack pointer, it
        // can miss C++ stack overflows in the stack guard at the start of JavaScript
        // functions. It would be very expensive to check the C++ stack pointer at
        // that location. The best solution seems to be to break the impasse by
        // adding checks at possible recursion points. What's more, we don't put
        // this stack check behind the USE_SIMULATOR define in order to keep
        // behavior the same between hardware and simulators.
        let check = StackLimitCheck::new(isolate);
        if check.js_has_overflowed(0) {
            isolate.stack_overflow();
            return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
        }
        cast::<JSAny, Self, _, _>(Execution::call(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(getter),
            DirectHandle::from_direct_handle_js_any(receiver),
            Vector::new(),
        ))
    }

    pub unsafe fn set_property_with_defined_setter(
        receiver: DirectHandle<JSAny, Handle<JSAny>>,
        setter: DirectHandle<JSReceiver>,
        value: DirectHandle<Self, Handle<Self>>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        let isolate = Isolate::Current();
        let mut args: [DirectHandle<Self, Handle<Self>>; 1] = [value];
        if Execution::call(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(setter),
            DirectHandle::from_direct_handle_js_any(receiver),
            vector_of_2(args.p()).to_vector(),
        )
        .is_empty()
        {
            return nothing::<bool>();
        }
        just(true)
    }

    /// Return the map of the root of object's prototype chain.
    pub unsafe fn get_prototype_chain_root_map(obj: TaggedObject, isolate: Ptr<Isolate>) -> Tagged<Map> {
        if is_smi_object(obj) {
            let native_context = <Tagged<Context>>::from_tagged(isolate.context().native_context());
            return native_context.number_function().initial_map();
        }
        let heap_object = cast::<HeapObject, Self, _, TaggedHeapObject>(obj);
        heap_object.map().get_prototype_chain_root_map(isolate)
    }

    pub unsafe fn get_or_create_hash(obj: TaggedObject, isolate: Ptr<Isolate>) -> TaggedSmi {
        let hash = Self::get_simple_hash(obj);
        if is_smi_object(hash) {
            return cast::<Smi, Self, _, _>(hash);
        }
        rt::dcheck!(is_js_receiver(obj));
        cast::<JSReceiver, Self, _, Tagged<JSReceiver>>(obj).get_or_create_identity_hash(isolate)
    }

    pub unsafe fn same_value(obj: TaggedObject, other: TaggedObject) -> bool {
        if other.eq(obj.base) {
            return true;
        }
        if is_number(obj) && is_number(other) {
            return Self::same_number_value(
                Self::number_value(cast::<Number, Self, _, _>(obj)),
                Self::number_value(cast::<Number, Self, _, _>(other)),
            );
        }
        if is_string(obj) && is_string(other) {
            return cast::<String, Self, _, Tagged<String>>(obj).equals(cast::<String, Self, _, _>(other));
        }
        if is_bigint(obj) && is_bigint(other) {
            return BigInt::equal_to_bigint(cast::<BigInt, Self, _, _>(obj), cast::<BigInt, Self, _, _>(other));
        }
        false
    }

    /// Checks whether this object has the same value as the given one.
    /// +0 and -0 are treated equal. Everything else is the same as SameValue.
    /// This function is implemented according to ES6, section 7.2.4 and is used
    /// by ES6 Map and Set.
    pub unsafe fn same_value_zero(obj: TaggedObject, other: TaggedObject) -> bool {
        if other.eq(obj.base) {
            return true;
        }
        if is_number(obj) && is_number(other) {
            let this_value = Self::number_value(cast::<Number, Self, _, _>(obj));
            let other_value = Self::number_value(cast::<Number, Self, _, _>(other));
            // +0 == -0 is true
            return this_value == other_value || (isnan_f64(this_value) && isnan_f64(other_value));
        }
        if is_string(obj) && is_string(other) {
            return cast::<String, Self, _, Tagged<String>>(obj).equals(cast::<String, Self, _, _>(other));
        }
        if is_bigint(obj) && is_bigint(other) {
            return BigInt::equal_to_bigint(cast::<BigInt, Self, _, _>(obj), cast::<BigInt, Self, _, _>(other));
        }
        false
    }

    /// ES6 section 9.4.2.3 ArraySpeciesCreate (part of it)
    pub unsafe fn array_species_constructor(
        isolate: Ptr<Isolate>,
        original_array: DirectHandle<JSAny, Handle<JSAny>>,
    ) -> MaybeDirectHandle<Self> {
        let default_species = DirectHandle::<Self, Handle<Self>>::from_handle_js_function(isolate.array_function());
        if !V8_FLAGS.builtin_subclassing.to_value() {
            return MaybeDirectHandle::from_direct_handle_2(default_species);
        }
        if is_js_array(original_array.deref().base)
            && cast::<JSArray, JSAny, _, DirectHandle<JSArray>>(original_array).has_array_prototype(isolate)
            && Protectors::is_array_species_lookup_chain_intact(isolate)
        {
            return MaybeDirectHandle::from_direct_handle_2(default_species);
        }
        let mut constructor =
            DirectHandle::<Self, Handle<Self>>::from_handle_undefined(isolate.factory().undefined_value());
        let is_array = Self::is_array(DirectHandle::from_direct_handle_js_any(original_array));
        maybe_return_null!(is_array);
        if is_array.from_just() {
            assign_return_on_exception_2!(
                constructor.p(),
                Self::get_property_isolate(
                    isolate,
                    original_array,
                    DirectHandle::from_handle_internalized_string(isolate.factory().constructor_string())
                )
            );
            if is_constructor(constructor.deref_object()) {
                let mut constructor_context = <DirectHandle<NativeContext>>::new();
                assign_return_on_exception!(
                    constructor_context.p(),
                    JSReceiver::get_function_realm(cast::<JSReceiver, Self, _, _>(constructor))
                );
                if constructor_context.deref().base.base.ne(isolate.native_context().deref().base.base)
                    && constructor.deref_object().eq(constructor_context.array_function().base.base)
                {
                    constructor =
                        DirectHandle::<Self, Handle<Self>>::from_handle_undefined(isolate.factory().undefined_value());
                }
            }
            if is_js_receiver(constructor.deref_object()) {
                assign_return_on_exception_2!(
                    constructor.p(),
                    JSReceiver::get_property(
                        isolate,
                        cast::<JSReceiver, Self, _, _>(constructor),
                        DirectHandle::from_handle_symbol(isolate.factory().species_symbol())
                    )
                );
                if is_null_object(constructor.deref_object()) {
                    constructor =
                        DirectHandle::<Self, Handle<Self>>::from_handle_undefined(isolate.factory().undefined_value());
                }
            }
        }
        if is_undefined_object(constructor.deref_object()) {
            MaybeDirectHandle::from_direct_handle_2(default_species)
        } else {
            if !is_constructor(constructor.deref_object()) {
                throw_new_error!(isolate, new_type_error(MessageTemplate::SpeciesNotConstructor));
            }
            MaybeDirectHandle::from_direct_handle_2(constructor)
        }
    }

    /// ES6 section 7.3.20 SpeciesConstructor ( O, defaultConstructor )
    pub unsafe fn species_constructor(
        isolate: Ptr<Isolate>,
        recv: DirectHandle<JSReceiver>,
        default_ctor: DirectHandle<JSFunction>,
    ) -> MaybeDirectHandle<Self> {
        let mut ctor_obj = DirectHandle::<Self, Handle<Self>>::new();
        assign_return_on_exception_2!(
            ctor_obj.p(),
            JSReceiver::get_property(
                isolate,
                recv,
                DirectHandle::from_handle_internalized_string(isolate.factory().constructor_string())
            )
        );
        if is_undefined_object(ctor_obj.deref_object()) {
            return MaybeDirectHandle::<Self>::from_direct_handle_js_function(default_ctor);
        }
        if !is_js_receiver(ctor_obj.deref_object()) {
            throw_new_error!(isolate, new_type_error(MessageTemplate::ConstructorNotReceiver));
        }
        let ctor = cast::<JSReceiver, Self, _, DirectHandle<JSReceiver>>(ctor_obj);
        let mut species = DirectHandle::<Self, Handle<Self>>::new();
        assign_return_on_exception_2!(
            species.p(),
            JSReceiver::get_property(
                isolate,
                ctor,
                DirectHandle::from_handle_symbol(isolate.factory().species_symbol())
            )
        );
        if is_null_or_undefined(species.deref_object()) {
            return MaybeDirectHandle::<Self>::from_direct_handle_js_function(default_ctor);
        }
        if is_constructor(species.deref_object()) {
            return MaybeDirectHandle::from_direct_handle_2(species);
        }
        throw_new_error!(isolate, new_type_error(MessageTemplate::SpeciesNotConstructor));
    }

    pub unsafe fn iteration_has_observable_effects(obj: TaggedObject) -> bool {
        // Check that this object is an array.
        if !is_js_array(obj) {
            return true;
        }
        let array = cast::<JSArray, Self, _, Tagged<JSArray>>(obj);
        // Check that we have the original ArrayPrototype.
        let array_proto = TaggedObject::from_tagged_impl(array.map().prototype().base.base);
        if !is_js_object(array_proto) {
            return true;
        }
        let native_context = *Ptr::to(&mut array.get_creation_context()).value_move();
        let initial_array_prototype = native_context.initial_array_prototype();
        if initial_array_prototype.base.base.ne(array_proto.base) {
            return true;
        }
        let isolate = Isolate::Current();
        // Check that the ArrayPrototype hasn't been modified in a way that would
        // affect iteration.
        if !Protectors::is_array_iterator_lookup_chain_intact(isolate) {
            return true;
        }
        // For FastPacked kinds, iteration will have the same effect as simply
        // accessing each property in order.
        let array_kind = array.get_elements_kind();
        if is_fast_packed_elements_kind(array_kind) {
            return false;
        }
        // For FastHoley kinds, an element access on a hole would cause a lookup on
        // the prototype. This could have different results if the prototype has been
        // changed.
        if is_holey_elements_kind(array_kind) && Protectors::is_no_elements_intact(isolate) {
            return false;
        }
        true
    }

    /// TC39 "Dynamic Code Brand Checks"
    pub unsafe fn is_code_like(obj: TaggedObject, isolate: Ptr<Isolate>) -> bool {
        is_js_receiver(obj) && cast::<JSReceiver, Self, _, Tagged<JSReceiver>>(obj).is_code_like(isolate)
    }
}

pub unsafe fn short_print(obj: TaggedObject, out: Ptr<IOFILE>) {
    rt::object!(os = OFStream::construct(out));
    print_brief(os.cast(), Ptr::to(&mut Brief::new(obj.base)));
}

pub unsafe fn short_print_string_stream(obj: TaggedObject, accumulator: Ptr<StringStream>) {
    rt::object!(os = ostringstream::construct());
    print_brief(os.cast(), Ptr::to(&mut Brief::new(obj.base)));
    rt::object!(string, t = os.str());
    (*accumulator).add(string_view::from_value(t.c_str()));
}

pub unsafe fn short_print_ostream(obj: TaggedObject, os: Ptr<ostream>) {
    print_brief(os, Ptr::to(&mut Brief::new(obj.base)));
}

pub unsafe fn print_object(os: Ptr<ostream>, obj: TaggedObject) -> Ptr<ostream> {
    short_print_ostream(obj, os);
    os
}

pub unsafe fn print_object_conversion(os: Ptr<ostream>, kind: ObjectConversion) -> Ptr<ostream> {
    match kind {
        ObjectConversion::ToNumber => print_str(os, c"ToNumber".p()),
        ObjectConversion::ToNumeric => print_str(os, c"ToNumeric".p()),
    }
}

rt::forward!(Ptr<ostream> as OpShl<ObjectConversion>: op_shl(os: Self, kind: ObjectConversion) -> Self = print_object_conversion);

pub unsafe fn print_brief(os: Ptr<ostream>, v: Ptr<Brief>) -> Ptr<ostream> {
    let maybe_object =
        TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr(v.value);
    let mut smi = TaggedSmi::new();
    let mut heap_object = TaggedHeapObject::new();
    if maybe_object.to_smi_with_value(smi.p()) {
        Smi::smi_print(smi, os);
    } else if maybe_object.is_cleared_weak() {
        print_str(os, c"[cleared]".p());
    } else if maybe_object.get_heap_object_if_weak_weak(heap_object.p()) {
        print_str(os, c"[weak] ".p());
        heap_object.heap_object_short_print(os);
    } else if maybe_object.get_heap_object_if_strong_weak(heap_object.p()) {
        heap_object.heap_object_short_print(os);
    } else {
        unreachable!();
    }
    os
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<Brief>>: op_shl(os: Self, v: Ptr<Brief>) -> Self = print_brief);

impl Smi {
    pub unsafe fn smi_print(smi: TaggedSmi, os: Ptr<ostream>) { os.shl_i32(smi.value()); }
}

impl Struct {
    pub unsafe fn brief_print_details(&self, os: Ptr<ostream>) {}
}

impl Tuple2 {
    pub unsafe fn brief_print_details(&self, os: Ptr<ostream>) {
        print_brief(
            print_str(print_brief(print_str(os, c" ".p()), Ptr::to(&mut Brief::new(self.value1().base))), c", ".p()),
            Ptr::to(&mut Brief::new(self.value2().base)),
        );
    }
}

impl MegaDomHandler {
    pub unsafe fn brief_print_details(&self, os: Ptr<ostream>) {
        print_brief(
            print_str(
                print_brief(print_str(os, c" ".p()), Ptr::to(&mut Brief::new(self.accessor(ACQUIRE_LOAD).base))),
                c", ".p(),
            ),
            Ptr::to(&mut Brief::new(self.context().base)),
        );
    }
}

impl ClassPositions {
    /// Dispatched behavior.
    pub unsafe fn brief_print_details(&self, os: Ptr<ostream>) {
        print_str(print_str(os, c" ".p()).shl_i32(self.start()), c", ".p()).shl_i32(self.end());
    }
}

impl CallableTask {
    pub unsafe fn brief_print_details(&self, os: Ptr<ostream>) {
        print_brief(print_str(os, c" callable=".p()), Ptr::to(&mut Brief::new(self.callable().base.base)));
    }
}

impl HeapObject {
    pub unsafe fn size_from_map(&self, map: Tagged<Map>) -> i32 {
        let instance_size = map.instance_size();
        if instance_size != VARIABLE_SIZE_SENTINEL {
            return instance_size;
        }
        // Only inline the most frequent cases.
        let instance_type = map.instance_type();
        if instance_type == instance_types::MAP_TYPE {
            return unchecked_cast_ptr::<Map, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if is_in_range_2(instance_type, instance_types::FIRST_FIXED_ARRAY_TYPE, instance_types::LAST_FIXED_ARRAY_TYPE) {
            return unchecked_cast_ptr::<FixedArray, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::ARRAY_LIST_TYPE {
            return unchecked_cast_ptr::<ArrayList, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::BYTE_ARRAY_TYPE {
            return unchecked_cast_ptr::<ByteArray, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE {
            return unchecked_cast_ptr::<ClosureFeedbackCellArray, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::FIXED_ARRAY_TYPE {
            return unchecked_cast_ptr::<FixedArray, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::FIXED_DOUBLE_ARRAY_TYPE {
            return unchecked_cast_ptr::<FixedDoubleArray, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE {
            return unchecked_cast_ptr::<ObjectBoilerplateDescription, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::REG_EXP_MATCH_INFO_TYPE {
            return unchecked_cast_ptr::<RegExpMatchInfo, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::SCRIPT_CONTEXT_TABLE_TYPE {
            return unchecked_cast_ptr::<ScriptContextTable, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE {
            return unchecked_cast_ptr::<SloppyArgumentsElements, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::WEAK_ARRAY_LIST_TYPE {
            return unchecked_cast_ptr::<WeakArrayList, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::WEAK_FIXED_ARRAY_TYPE {
            return unchecked_cast_ptr::<WeakFixedArray, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE {
            return unchecked_cast_ptr::<WeakHomomorphicFixedArray, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE {
            return unchecked_cast_ptr::<SloppyArgumentsElements, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if is_in_range_2(instance_type, instance_types::FIRST_CONTEXT_TYPE, instance_types::LAST_CONTEXT_TYPE) {
            if instance_type == instance_types::NATIVE_CONTEXT_TYPE {
                return NativeContext::SIZE as i32;
            }
            return Context::size_for(unchecked_cast_ptr::<Context, _, TaggedHeapObject>(self.p()).length());
        }
        if instance_type == instance_types::SEQ_ONE_BYTE_STRING_TYPE
            || instance_type == instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE
            || instance_type == instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE
        {
            // Strings may get concurrently truncated, hence we have to access its
            // length synchronized.
            return SeqOneByteString::size_for(
                unchecked_cast_ptr::<SeqOneByteString, _, TaggedHeapObject>(self.p())
                    .length_with_acquire_load_tag(ACQUIRE_LOAD) as i32,
            );
        }
        if instance_type == instance_types::BYTECODE_ARRAY_TYPE {
            return BytecodeArray::size_for(
                unchecked_cast_ptr::<BytecodeArray, _, TaggedHeapObject>(self.p()).length_with_tag(ACQUIRE_LOAD),
            );
        }
        if instance_type == instance_types::FREE_SPACE_TYPE {
            return unchecked_cast_ptr::<FreeSpace, _, TaggedHeapObject>(self.p())
                .size_with_relaxed_load_tag(RELAXED_LOAD);
        }
        if instance_type == instance_types::SEQ_TWO_BYTE_STRING_TYPE
            || instance_type == instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE
            || instance_type == instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE
        {
            // Strings may get concurrently truncated, hence we have to access its
            // length synchronized.
            return SeqTwoByteString::size_for(
                unchecked_cast_ptr::<SeqTwoByteString, _, TaggedHeapObject>(self.p())
                    .length_with_acquire_load_tag(ACQUIRE_LOAD) as i32,
            );
        }
        if instance_type == instance_types::FIXED_DOUBLE_ARRAY_TYPE {
            return unchecked_cast_ptr::<FixedDoubleArray, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::TRUSTED_FIXED_ARRAY_TYPE {
            return unchecked_cast_ptr::<TrustedFixedArray, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::PROTECTED_FIXED_ARRAY_TYPE {
            return unchecked_cast_ptr::<ProtectedFixedArray, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE {
            return unchecked_cast_ptr::<ProtectedWeakFixedArray, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE {
            return unchecked_cast_ptr::<TrustedWeakFixedArray, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::TRUSTED_BYTE_ARRAY_TYPE {
            return unchecked_cast_ptr::<TrustedByteArray, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::FEEDBACK_METADATA_TYPE {
            return unchecked_cast_ptr::<FeedbackMetadata, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::DESCRIPTOR_ARRAY_TYPE {
            return DescriptorArray::size_for(
                unchecked_cast_ptr::<DescriptorArray, _, TaggedHeapObject>(self.p()).number_of_all_descriptors() as i32,
            );
        }
        if is_in_range_2(
            instance_type,
            instance_types::FIRST_WEAK_FIXED_ARRAY_TYPE,
            instance_types::LAST_WEAK_FIXED_ARRAY_TYPE,
        ) {
            return unchecked_cast_ptr::<WeakFixedArray, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::WEAK_ARRAY_LIST_TYPE {
            return unchecked_cast_ptr::<WeakArrayList, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::SMALL_ORDERED_HASH_SET_TYPE {
            return SmallOrderedHashTableImpl::<SmallOrderedHashSet>::size_for::<
                { SmallOrderedHashSet::ENTRY_SIZE },
                { SmallOrderedHashSet::PREFIX_SIZE },
            >(unchecked_cast_ptr::<SmallOrderedHashSet, _, TaggedHeapObject>(self.p()).capacity());
        }
        if instance_type == instance_types::SMALL_ORDERED_HASH_MAP_TYPE {
            return SmallOrderedHashTableImpl::<SmallOrderedHashMap>::size_for::<
                { SmallOrderedHashMap::ENTRY_SIZE },
                { SmallOrderedHashMap::PREFIX_SIZE },
            >(unchecked_cast_ptr::<SmallOrderedHashMap, _, TaggedHeapObject>(self.p()).capacity());
        }
        if instance_type == instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE {
            return SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::size_for::<
                { SmallOrderedNameDictionary::ENTRY_SIZE },
                { SmallOrderedNameDictionary::PREFIX_SIZE },
            >(
                unchecked_cast_ptr::<SmallOrderedNameDictionary, _, TaggedHeapObject>(self.p()).capacity()
            );
        }
        if instance_type == instance_types::SWISS_NAME_DICTIONARY_TYPE {
            return SwissNameDictionary::size_for(
                unchecked_cast_ptr::<SwissNameDictionary, _, TaggedHeapObject>(self.p()).capacity(),
            ) as i32;
        }
        if instance_type == instance_types::PROPERTY_ARRAY_TYPE {
            return PropertyArray::size_for(
                *Ptr::to(
                    &mut unchecked_cast_ptr::<PropertyArray, _, TaggedHeapObject>(self.p())
                        .length_with_acquire_load_tag(ACQUIRE_LOAD),
                )
                .value_move() as i32,
            );
        }
        if instance_type == instance_types::SCOPE_INFO_TYPE {
            return unchecked_cast_ptr::<ScopeInfo, _, TaggedHeapObject>(self.p()).allocated_size();
        }
        if instance_type == instance_types::FEEDBACK_VECTOR_TYPE {
            return FeedbackVector::size_for(
                *Ptr::to(&mut unchecked_cast_ptr::<FeedbackVector, _, TaggedHeapObject>(self.p()).length()).value_move()
                    as i32,
            );
        }
        if instance_type == instance_types::BIGINT_TYPE {
            return BigInt::size_for(unchecked_cast_ptr::<BigInt, _, TaggedHeapObject>(self.p()).length()) as i32;
        }
        if instance_type == instance_types::PREPARSE_DATA_TYPE {
            let data = unchecked_cast_ptr::<PreparseData, _, TaggedHeapObject>(self.p());
            return PreparseData::size_for(data.data_length(), data.children_length());
        }
        if instance_type == instance_types::INSTRUCTION_STREAM_TYPE {
            return unchecked_cast_ptr::<InstructionStream, _, TaggedHeapObject>(self.p()).size();
        }
        if instance_type == instance_types::COVERAGE_INFO_TYPE {
            return CoverageInfo::size_for(
                unchecked_cast_ptr::<CoverageInfo, _, TaggedHeapObject>(self.p()).slot_count(),
            );
        }
        if instance_type == instance_types::WASM_TYPE_INFO_TYPE {
            return WasmTypeInfo::size_for(
                unchecked_cast_ptr::<WasmTypeInfo, _, TaggedHeapObject>(self.p()).supertypes_length(),
            );
        }
        if instance_type == instance_types::WASM_STRUCT_TYPE {
            return WasmStruct::gc_safe_size(map);
        }
        if instance_type == instance_types::WASM_CUSTOM_MAP_TYPE {
            // Not a typo: WasmCustomMap reuses some WasmStruct infrastructure.
            return WasmStruct::gc_safe_size(map);
        }
        if instance_type == instance_types::WASM_ARRAY_TYPE {
            return WasmArray::size_for(
                map,
                unchecked_cast_ptr::<WasmArray, _, TaggedHeapObject>(self.p()).length() as i32,
            );
        }
        if instance_type == instance_types::WASM_NULL_TYPE {
            return WasmNull::SIZE;
        }
        if instance_type == instance_types::WASM_DISPATCH_TABLE_TYPE {
            return WasmDispatchTable::size_for(
                unchecked_cast_ptr::<WasmDispatchTable, _, TaggedHeapObject>(self.p()).capacity(),
            );
        }
        if instance_type == instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE {
            return WasmDispatchTableForImports::size_for(
                unchecked_cast_ptr::<WasmDispatchTableForImports, _, TaggedHeapObject>(self.p()).length(),
            );
        }
        if instance_type == instance_types::DOUBLE_STRING_CACHE_TYPE {
            return DoubleStringCache::size_for(
                unchecked_cast_ptr::<DoubleStringCache, _, TaggedHeapObject>(self.p()).capacity() as i32,
            );
        }
        if instance_type == instance_types::EMBEDDER_DATA_ARRAY_TYPE {
            return EmbedderDataArray::size_for(
                unchecked_cast_ptr::<EmbedderDataArray, _, TaggedHeapObject>(self.p()).length(),
            );
        }
        if instance_type == instance_types::HOLE_TYPE {
            return size_of::<Hole>() as i32;
        }
        if instance_type == instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE {
            return TurboshaftWord32SetType::size_for(
                unchecked_cast_ptr::<TurboshaftWord32SetType, _, TaggedHeapObject>(self.p()).set_size() as i32,
            );
        }
        if instance_type == instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE {
            return TurboshaftWord64SetType::size_for(
                unchecked_cast_ptr::<TurboshaftWord64SetType, _, TaggedHeapObject>(self.p()).set_size() as i32,
            );
        }
        if instance_type == instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE {
            return TurboshaftFloat64SetType::size_for(
                unchecked_cast_ptr::<TurboshaftFloat64SetType, _, TaggedHeapObject>(self.p()).set_size() as i32,
            );
        }
        unreachable!()
    }

    pub unsafe fn safe_size_from_map(&self, map: Tagged<Map>) -> SafeHeapObjectSize {
        let unsafe_size = self.size_from_map(map);
        // The uint32_t cast may convert a negative number into any index within 4G.
        // Subsequently converting this size to other unsigned sizes is safe as
        // there's just extensions with zeros.
        SafeHeapObjectSize::new(unsafe_size as u32)
    }

    pub unsafe fn needs_rehashing(&self) -> bool { self.needs_rehashing_with_instance_type(self.map().instance_type()) }

    /// Whether the object needs rehashing. That is the case if the object's
    /// content depends on v8_flags.hash_seed. When the object is deserialized into
    /// a heap with a different hash seed, these objects need to adapt.
    pub unsafe fn needs_rehashing_with_instance_type(&self, instance_type: InstanceType) -> bool {
        // DCHECK_EQ(instance_type, map()->instance_type());
        match instance_type {
            instance_types::DESCRIPTOR_ARRAY_TYPE => {
                cast_ptr::<DescriptorArray, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .number_of_descriptors()
                    > 1
            }
            instance_types::TRANSITION_ARRAY_TYPE => {
                cast_ptr::<TransitionArray, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .number_of_transitions()
                    > 1
            }
            instance_types::ORDERED_HASH_MAP_TYPE | instance_types::ORDERED_HASH_SET_TYPE => {
                // We'll rehash from the JSMap or JSSet referencing them.
                false
            }
            instance_types::NAME_DICTIONARY_TYPE
            | instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE
            | instance_types::REGISTERED_SYMBOL_TABLE_TYPE
            | instance_types::GLOBAL_DICTIONARY_TYPE
            | instance_types::NUMBER_DICTIONARY_TYPE
            | instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE
            | instance_types::HASH_TABLE_TYPE
            | instance_types::SMALL_ORDERED_HASH_MAP_TYPE
            | instance_types::SMALL_ORDERED_HASH_SET_TYPE
            | instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE
            | instance_types::SWISS_NAME_DICTIONARY_TYPE
            | instance_types::JS_MAP_TYPE
            | instance_types::JS_SET_TYPE => true,
            _ => false,
        }
    }

    /// Rehashing support is not implemented for all objects that need rehashing.
    /// With objects that need rehashing but cannot be rehashed, rehashing has to
    /// be disabled.
    pub unsafe fn can_be_rehashed(&self) -> bool {
        rt::dcheck!(self.needs_rehashing());
        match self.map().instance_type() {
            instance_types::JS_MAP_TYPE | instance_types::JS_SET_TYPE => true,
            instance_types::ORDERED_HASH_MAP_TYPE | instance_types::ORDERED_HASH_SET_TYPE => {
                // We'll rehash from the JSMap or JSSet referencing them.
                unreachable!()
            }
            instance_types::ORDERED_NAME_DICTIONARY_TYPE => false,
            instance_types::NAME_DICTIONARY_TYPE
            | instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE
            | instance_types::REGISTERED_SYMBOL_TABLE_TYPE
            | instance_types::GLOBAL_DICTIONARY_TYPE
            | instance_types::NUMBER_DICTIONARY_TYPE
            | instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE
            | instance_types::SWISS_NAME_DICTIONARY_TYPE => true,
            instance_types::DESCRIPTOR_ARRAY_TYPE => true,
            instance_types::TRANSITION_ARRAY_TYPE => true,
            instance_types::SMALL_ORDERED_HASH_MAP_TYPE => {
                cast_ptr::<SmallOrderedHashMap, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .number_of_elements()
                    == 0
            }
            instance_types::SMALL_ORDERED_HASH_SET_TYPE => {
                cast_ptr::<SmallOrderedHashMap, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .number_of_elements()
                    == 0
            }
            instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE => {
                cast_ptr::<SmallOrderedNameDictionary, _, TaggedHeapObject>(
                    self.p(),
                    SourceLocation::current_if_debug(),
                )
                .number_of_elements()
                    == 0
            }
            _ => false,
        }
    }

    /// Rehash the object based on the layout inferred from its map.
    pub unsafe fn rehash_based_on_map_isolate(&self, isolate: Ptr<Isolate>) {
        match self.map().instance_type() {
            instance_types::HASH_TABLE_TYPE => {
                cast_ptr::<ObjectHashTable, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).rehash::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }, ObjectHashTableShapeBase, 2, { ObjectHashTableShapeBase::ENTRY_SIZE }>();
            }
            instance_types::NAME_DICTIONARY_TYPE => {
                cast_ptr::<NameDictionary, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).rehash::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, BaseNameDictionaryShape, 3, { NameDictionaryShape::ENTRY_SIZE }>();
            }
            instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE => {
                cast_ptr::<NameToIndexHashTable, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).rehash::<{ HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE }, { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX }, NameToIndexShape, 2, { NameToIndexShape::ENTRY_SIZE }>();
            }
            instance_types::REGISTERED_SYMBOL_TABLE_TYPE => {
                cast_ptr::<RegisteredSymbolTable, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).rehash::<{ HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ENTRY_SIZE }, { HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ELEMENTS_START_INDEX }, RegisteredSymbolTableShape, 2, { RegisteredSymbolTableShape::ENTRY_SIZE }>();
            }
            instance_types::SWISS_NAME_DICTIONARY_TYPE => {
                cast_ptr::<SwissNameDictionary, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .rehash(isolate);
            }
            instance_types::GLOBAL_DICTIONARY_TYPE => {
                cast_ptr::<GlobalDictionary, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).rehash::<{ HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }, GlobalDictionaryShape, 1, { GlobalDictionaryShape::ENTRY_SIZE }>();
            }
            instance_types::NUMBER_DICTIONARY_TYPE => {
                cast_ptr::<NumberDictionary, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).rehash::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, NumberDictionaryBaseShape, 3, { NumberDictionaryShape::ENTRY_SIZE }>();
            }
            instance_types::SIMPLE_NAME_DICTIONARY_TYPE => {
                cast_ptr::<SimpleNameDictionary, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).rehash::<{ HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ELEMENTS_START_INDEX }, BaseNameDictionaryShape, 2, { SimpleNameDictionaryShape::ENTRY_SIZE }>();
            }
            instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE => {
                cast_ptr::<SimpleNumberDictionary, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).rehash::<{ HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, NumberDictionaryBaseShape, 2, { SimpleNumberDictionaryShape::ENTRY_SIZE }>();
            }
            instance_types::DESCRIPTOR_ARRAY_TYPE => {
                // DCHECK_LE(1, Cast<DescriptorArray>(this)->number_of_descriptors());
                cast_ptr::<DescriptorArray, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).sort();
            }
            instance_types::TRANSITION_ARRAY_TYPE => {
                cast_ptr::<TransitionArray, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .sort(true);
            }
            // DCHECK_EQ(0, Cast<SmallOrderedHashMap>(this)->NumberOfElements());
            // DCHECK_EQ(0, Cast<SmallOrderedHashSet>(this)->NumberOfElements());
            instance_types::SMALL_ORDERED_HASH_MAP_TYPE => {}
            instance_types::SMALL_ORDERED_HASH_SET_TYPE => {}
            instance_types::ORDERED_HASH_MAP_TYPE | instance_types::ORDERED_HASH_SET_TYPE => {
                // We'll rehash from the JSMap or JSSet referencing them.
                unreachable!();
            }
            instance_types::JS_MAP_TYPE => {
                cast_ptr::<JSMap, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .rehash(isolate.as_isolate());
            }
            instance_types::JS_SET_TYPE => {
                cast_ptr::<JSSet, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .rehash(isolate.as_isolate());
            }
            // DCHECK_EQ(0, Cast<SmallOrderedNameDictionary>(this)->NumberOfElements());
            instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE => {}
            instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE | instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE => {
                // Rare case, rehash read-only space strings before they are sealed.
                // DCHECK(ReadOnlyHeap::Contains(this));
                cast_ptr::<String, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).ensure_hash();
            }
            _ => {
                // TODO(ishell): remove once b/326043780 is no longer an issue.
                isolate.as_isolate().push_params_and_die(
                    c"unexpected instance type in RehashBasedOnMap".p(),
                    Ptr::new(self.ptr() as *mut rt::c_void),
                    Ptr::new(self.map().base.base.ptr() as *mut rt::c_void),
                    Ptr::new(self.map().instance_type() as usize as *mut rt::c_void),
                    Ptr::null(),
                    Ptr::null(),
                    Ptr::null(),
                );
            }
        }
    }

    pub unsafe fn rehash_based_on_map_local_isolate(&self, isolate: Ptr<LocalIsolate>) {
        match self.map().instance_type() {
            instance_types::HASH_TABLE_TYPE => {
                cast_ptr::<ObjectHashTable, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).rehash::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }, ObjectHashTableShapeBase, 2, { ObjectHashTableShapeBase::ENTRY_SIZE }>();
            }
            instance_types::NAME_DICTIONARY_TYPE => {
                cast_ptr::<NameDictionary, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).rehash::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, BaseNameDictionaryShape, 3, { NameDictionaryShape::ENTRY_SIZE }>();
            }
            instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE => {
                cast_ptr::<NameToIndexHashTable, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).rehash::<{ HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE }, { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX }, NameToIndexShape, 2, { NameToIndexShape::ENTRY_SIZE }>();
            }
            instance_types::REGISTERED_SYMBOL_TABLE_TYPE => {
                cast_ptr::<RegisteredSymbolTable, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).rehash::<{ HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ENTRY_SIZE }, { HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ELEMENTS_START_INDEX }, RegisteredSymbolTableShape, 2, { RegisteredSymbolTableShape::ENTRY_SIZE }>();
            }
            instance_types::SWISS_NAME_DICTIONARY_TYPE => {
                cast_ptr::<SwissNameDictionary, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .rehash(isolate);
            }
            instance_types::GLOBAL_DICTIONARY_TYPE => {
                cast_ptr::<GlobalDictionary, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).rehash::<{ HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }, GlobalDictionaryShape, 1, { GlobalDictionaryShape::ENTRY_SIZE }>();
            }
            instance_types::NUMBER_DICTIONARY_TYPE => {
                cast_ptr::<NumberDictionary, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).rehash::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, NumberDictionaryBaseShape, 3, { NumberDictionaryShape::ENTRY_SIZE }>();
            }
            instance_types::SIMPLE_NAME_DICTIONARY_TYPE => {
                cast_ptr::<SimpleNameDictionary, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).rehash::<{ HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ELEMENTS_START_INDEX }, BaseNameDictionaryShape, 2, { SimpleNameDictionaryShape::ENTRY_SIZE }>();
            }
            instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE => {
                cast_ptr::<SimpleNumberDictionary, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).rehash::<{ HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, NumberDictionaryBaseShape, 2, { SimpleNumberDictionaryShape::ENTRY_SIZE }>();
            }
            instance_types::DESCRIPTOR_ARRAY_TYPE => {
                // DCHECK_LE(1, Cast<DescriptorArray>(this)->number_of_descriptors());
                cast_ptr::<DescriptorArray, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).sort();
            }
            instance_types::TRANSITION_ARRAY_TYPE => {
                cast_ptr::<TransitionArray, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .sort(true);
            }
            // DCHECK_EQ(0, Cast<SmallOrderedHashMap>(this)->NumberOfElements());
            // DCHECK_EQ(0, Cast<SmallOrderedHashSet>(this)->NumberOfElements());
            instance_types::SMALL_ORDERED_HASH_MAP_TYPE => {}
            instance_types::SMALL_ORDERED_HASH_SET_TYPE => {}
            instance_types::ORDERED_HASH_MAP_TYPE | instance_types::ORDERED_HASH_SET_TYPE => {
                // We'll rehash from the JSMap or JSSet referencing them.
                unreachable!();
            }
            instance_types::JS_MAP_TYPE => {
                cast_ptr::<JSMap, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .rehash(isolate.as_isolate());
            }
            instance_types::JS_SET_TYPE => {
                cast_ptr::<JSSet, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug())
                    .rehash(isolate.as_isolate());
            }
            // DCHECK_EQ(0, Cast<SmallOrderedNameDictionary>(this)->NumberOfElements());
            instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE => {}
            instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE | instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE => {
                // Rare case, rehash read-only space strings before they are sealed.
                // DCHECK(ReadOnlyHeap::Contains(this));
                cast_ptr::<String, _, TaggedHeapObject>(self.p(), SourceLocation::current_if_debug()).ensure_hash();
            }
            _ => {
                // TODO(ishell): remove once b/326043780 is no longer an issue.
                isolate.as_isolate().push_params_and_die(
                    c"unexpected instance type in RehashBasedOnMap".p(),
                    Ptr::new(self.ptr() as *mut rt::c_void),
                    Ptr::new(self.map().base.base.ptr() as *mut rt::c_void),
                    Ptr::new(self.map().instance_type() as usize as *mut rt::c_void),
                    Ptr::null(),
                    Ptr::null(),
                    Ptr::null(),
                );
            }
        }
    }
}

rt::forward!(HeapObject as RehashBasedOnMap<Isolate>: rehash_based_on_map(&self, isolate: Ptr<Isolate>) = Self::rehash_based_on_map_isolate);
rt::forward!(HeapObject as RehashBasedOnMap<LocalIsolate>: rehash_based_on_map(&self, isolate: Ptr<LocalIsolate>) = Self::rehash_based_on_map_local_isolate);

impl HeapObject {
    pub unsafe fn check_required_alignment(&self) -> bool {
        let in_shared_space =
            InSharedSpace::new(HeapLayout::in_writable_shared_space(TaggedHeapObject::from_heap_object(self.p())));
        let alignment = Self::required_alignment_in_shared_space(in_shared_space, self.map());
        check_eq!(
            0,
            MainAllocator::get_fill_to_align(self.address(), alignment),
            c"0 == MainAllocator::GetFillToAlign(address(), alignment)"
        );
        true
    }
}

impl DescriptorArray {
    /// Generalizes constness, representation and field type of all field
    /// descriptors.
    pub unsafe fn generalize_all_fields(&self) {
        let length = self.number_of_descriptors() as i32;
        let range = InternalIndexRange::new(length as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let mut details = self.get_details(i);
            details = details.copy_with_representation(Representation::tagged());
            if matches!(details.location(), PropertyLocation::Field) {
                rt::dcheck!(matches!(details.kind(), PropertyKind::Data));
                self.set_value(i, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_field_type(FieldType::any()));
            }
            self.set_details(i, details);
            begin.inc();
        }
    }
}

impl Object {
    pub unsafe fn set_property_isolate(
        isolate: Ptr<Isolate>,
        object: DirectHandle<JSAny, Handle<JSAny>>,
        name: DirectHandle<Name>,
        value: DirectHandle<Self, Handle<Self>>,
        store_origin: StoreOrigin,
        should_throw: Maybe<ShouldThrow>,
    ) -> MaybeHandle<Self> {
        rt::local!(it = LookupIterator::construct(isolate, object, name, LookupIteratorConfiguration::DEFAULT));
        if Self::set_property(it, value, store_origin, should_throw).is_empty() {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeHandle::from_handle_2(indirect_handle_with_isolate(value, isolate))
    }

    /// Helper for set_property and set_super_property.
    /// Return value is only meaningful if [found] is set to true on return.
    pub unsafe fn set_property_internal(
        it: Ptr<LookupIterator>,
        mut value: DirectHandle<Self, Handle<Self>>,
        mut should_throw: Maybe<ShouldThrow>,
        store_origin: StoreOrigin,
        found: Ptr<bool>,
    ) -> Maybe<bool> {
        it.update_protector(MaybeDirectHandle::new(), MaybeDirectHandle::new());
        rt::dcheck!(it.is_found());
        // Make sure that the top context does not change when doing callbacks or
        // interceptor calls.
        loop {
            'next: {
                let on = it.state();
                match on {
                    LookupIteratorState::ACCESS_CHECK => {
                        if it.has_access() {
                            break 'next;
                        }
                        // Check whether it makes sense to reuse the lookup iterator. Here it
                        // might still call into setters up the prototype chain.
                        return JSObject::set_property_with_failed_access_check(it, value, should_throw);
                    }
                    LookupIteratorState::JSPROXY => {
                        let mut receiver = it.get_receiver();
                        // In case of global IC, the receiver is the global object. Replace by
                        // the global proxy.
                        if is_js_global_object(receiver.deref().base) {
                            receiver = DirectHandle::<JSAny, Handle<JSAny>>::from_direct_handle_js_global_proxy(
                                direct_handle_tagged(
                                    cast::<JSGlobalObject, JSAny, _, Tagged<JSGlobalObject>>(receiver.deref())
                                        .global_proxy(),
                                    it.isolate(),
                                ),
                            );
                        }
                        return JSProxy::set_property(
                            it.get_holder::<JSProxy, Handle_2<JSProxy>>(),
                            it.get_name(),
                            value,
                            receiver,
                            should_throw,
                        );
                    }
                    LookupIteratorState::WASM_OBJECT => {
                        // Continue to the prototype, if present.
                    }
                    LookupIteratorState::INTERCEPTOR => {
                        if it.holder_is_receiver_or_hidden_prototype() {
                            // In case we are executing contextual store to a global object with
                            // an interceptor in strict mode, we need to check that the property
                            // actually exists before calling the setter. See
                            // https://tc39.es/ecma262/#sec-object-environment-records-setmutablebinding-n-v-s
                            if is_js_global_object(it.get_receiver().deref().base) {
                                let isolate = it.isolate();
                                let should_throw_value = get_should_throw(isolate, should_throw);
                                should_throw = just_copy(should_throw_value);
                                if matches!(should_throw_value, ShouldThrow::ThrowOnError) {
                                    let maybe_attributes = JSObject::get_property_attributes_with_interceptor(it);
                                    if maybe_attributes.is_nothing() {
                                        return nothing::<bool>();
                                    }
                                    if (maybe_attributes.from_just() & READ_ONLY) != 0 {
                                        return Self::write_to_read_only_property(it, value, should_throw);
                                    }
                                    if maybe_attributes.from_just() == ABSENT {
                                        // Interceptor doesn't have the property, continue lookup.
                                        break 'next;
                                    }
                                }
                            }
                            let mut result = InterceptorResult::False;
                            if !JSObject::set_property_with_interceptor(it, should_throw, value).to(result.p()) {
                                // An exception was thrown in the interceptor. Propagate.
                                return nothing::<bool>();
                            }
                            match result {
                                InterceptorResult::False => {
                                    // Throw type_error if necessary in case the callback failed
                                    // to set the property.
                                    let isolate = it.isolate();
                                    return_failure!(
                                        isolate,
                                        get_should_throw(isolate, should_throw),
                                        new_type_error_with_2_args_js_any_direct_handle_name(
                                            MessageTemplate::StrictCannotSetProperty,
                                            it.get_name(),
                                            it.get_receiver()
                                        )
                                    );
                                }
                                InterceptorResult::True => return just(true),
                                InterceptorResult::NotIntercepted => {
                                    // Proceed lookup.
                                }
                            }
                            // Assuming that the callback has side effects, we use
                            // Object::set_super_property() which works properly regardless on
                            // whether the property was present on the receiver or not when
                            // storing to the receiver.
                            // Proceed lookup from the next state.
                            it.next();
                        } else {
                            let maybe_attributes = JSObject::get_property_attributes_with_interceptor(it);
                            if maybe_attributes.is_nothing() {
                                return nothing::<bool>();
                            }
                            if (maybe_attributes.from_just() & READ_ONLY) != 0 {
                                return Self::write_to_read_only_property(it, value, should_throw);
                            }
                            // At this point we might have called interceptor's query or getter
                            // callback. Assuming that the callbacks have side effects, we use
                            // Object::set_super_property() which works properly regardless on
                            // whether the property was present on the receiver or not when
                            // storing to the receiver.
                            if maybe_attributes.from_just() == ABSENT {
                                // Proceed lookup from the next state.
                                it.next();
                            } else {
                                // Finish lookup in order to make Object::set_super_property() store
                                // property to the receiver.
                                it.not_found();
                            }
                        }
                        return Self::set_super_property(it, value, store_origin, should_throw);
                    }
                    LookupIteratorState::MODULE_NAMESPACE => {
                        let isolate = it.isolate();
                        return_failure!(
                            isolate,
                            get_should_throw(isolate, should_throw),
                            new_type_error_with_2_args_js_any_direct_handle_name(
                                MessageTemplate::StrictCannotSetProperty,
                                it.get_name(),
                                it.get_receiver()
                            )
                        );
                    }
                    LookupIteratorState::ACCESSOR => {
                        if it.is_read_only() {
                            return Self::write_to_read_only_property(it, value, should_throw);
                        }
                        let accessors = LookupIterator::get_accessors(it.raw());
                        if is_accessor_info(accessors.deref_object()) && !it.holder_is_receiver_or_hidden_prototype() {
                            *found.m() = false;
                            return nothing::<bool>();
                        }
                        return Self::set_property_with_accessor_object(it, accessors, value, should_throw);
                    }
                    LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND
                    | LookupIteratorState::DATA
                    | LookupIteratorState::NOT_FOUND
                    | LookupIteratorState::TRANSITION => {
                        if on == LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND {
                            // IntegerIndexedElementSet converts value to a Number/BigInt prior to
                            // the bounds check. The bounds check has already happened here, but
                            // perform the possibly effectful to_number (or ToBigInt) operation
                            // anyways.
                            let holder = it.get_holder::<JSTypedArray, Handle_2<JSTypedArray>>();
                            // The index found case uses holder_is_receiver_or_hidden_prototype()
                            // in below "case LookupIterator::DATA" to check
                            // "i. If SameValue(O, Receiver) is true..." of the spec.
                            // https://tc39.es/ecma262/#sec-typedarray-set
                            if it.holder_is_receiver() {
                                let mut converted_value = DirectHandle::<Self, Handle<Self>>::new();
                                if holder.type_() == EXTERNAL_BIGINT64_ARRAY
                                    || holder.type_() == EXTERNAL_BIG_UINT64_ARRAY
                                {
                                    if !BigInt::from_object_direct_handle(it.isolate(), value)
                                        .to_bigint(converted_value.p())
                                    {
                                        rt::dcheck!(it.isolate().has_exception());
                                        return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                                    }
                                } else if !Self::to_number_object_direct_handle(it.isolate(), value)
                                    .to_number(converted_value.p())
                                {
                                    rt::dcheck!(it.isolate().has_exception());
                                    return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                                }
                                // For RAB/GSABs, the above conversion might grow the buffer so that
                                // the index is no longer out of bounds. Redo the bounds check and try
                                // again.
                                it.recheck_typed_array_bounds();
                                value = converted_value;
                            }
                            if !matches!(it.state(), LookupIteratorState::DATA) {
                                // Still out of bounds.
                                rt::dcheck!(matches!(it.state(), LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND));
                                // FIXME: Throw a type_error if the holder is detached here
                                // (IntegerIndexedElementSet step 5).

                                // TODO(verwaest): Per spec, we should return false here (steps 6-9
                                // in IntegerIndexedElementSet), resulting in an exception being
                                // thrown on OOB accesses in strict code. Historically, v8 has not
                                // done made this change due to uncertainty about web compat.
                                // (v8:4901)
                                return just(true);
                            }
                        }
                        if matches!(on, LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND | LookupIteratorState::DATA) {
                            if it.is_read_only() {
                                return Self::write_to_read_only_property(it, value, should_throw);
                            }
                            if it.holder_is_receiver_or_hidden_prototype() {
                                return Self::set_data_property(it, value);
                            }
                        }
                        *found.m() = false;
                        return nothing::<bool>();
                    }
                    LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                        return Self::write_to_read_only_property(it, value, should_throw);
                    }
                }
            }
            it.next();
        }
    }

    /// If the receiver is the JSGlobalObject, the store was contextual. In case
    /// the property did not exist yet on the global object itself, we have to
    /// throw a reference error in strict mode.  In sloppy mode, we continue.
    /// Returns false if the exception was thrown, otherwise true.
    pub unsafe fn check_contextual_store_to_js_global_object(
        it: Ptr<LookupIterator>,
        should_throw: Maybe<ShouldThrow>,
    ) -> bool {
        let isolate = it.isolate();
        if is_js_global_object(it.get_receiver().deref().base)
            && matches!(get_should_throw(isolate, should_throw), ShouldThrow::ThrowOnError)
        {
            if matches!(it.state(), LookupIteratorState::TRANSITION) {
                // The property cell that we have created is garbage because we are going
                // to throw now instead of putting it into the global dictionary. However,
                // the cell might already have been stored into the feedback vector, so
                // we must invalidate it nevertheless.
                it.transition_cell().clear_and_invalidate(isolate);
            }
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_reference_error_with_args_name_direct_handle(MessageTemplate::NotDefined, it.get_name())
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return false;
        }
        true
    }

    pub unsafe fn set_property(
        it: Ptr<LookupIterator>,
        value: DirectHandle<Self, Handle<Self>>,
        store_origin: StoreOrigin,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        if it.is_found() {
            let mut found = true;
            let result = Self::set_property_internal(it, value, should_throw, store_origin, found.p());
            if found {
                return result;
            }
        }
        if !Self::check_contextual_store_to_js_global_object(it, should_throw) {
            return nothing::<bool>();
        }
        Self::add_data_property(it, value, NONE, should_throw, store_origin, EnforceDefineSemantics::Set)
    }

    pub unsafe fn set_super_property(
        it: Ptr<LookupIterator>,
        value: DirectHandle<Self, Handle<Self>>,
        store_origin: StoreOrigin,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        let isolate = it.isolate();
        if it.is_found() {
            let mut found = true;
            let result = Self::set_property_internal(it, value, should_throw, store_origin, found.p());
            if found {
                return result;
            }
        }
        it.update_protector(MaybeDirectHandle::new(), MaybeDirectHandle::new());
        // The property either doesn't exist on the holder or exists there as a data
        // property.

        if !is_js_receiver(it.get_receiver().deref().base) {
            return Self::write_to_read_only_property(it, value, should_throw);
        }
        let receiver = cast::<JSReceiver, JSAny, _, DirectHandle<JSReceiver>>(it.get_receiver());
        // Note, the callers rely on the fact that this code is redoing the full own
        // lookup from scratch.
        rt::local!(
            own_lookup = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(receiver),
                it.get_key(),
                LookupIteratorConfiguration::OWN
            )
        );
        loop {
            let on = own_lookup.state();
            match on {
                LookupIteratorState::ACCESS_CHECK => {
                    if !own_lookup.has_access() {
                        return JSObject::set_property_with_failed_access_check(own_lookup, value, should_throw);
                    }
                }
                LookupIteratorState::ACCESSOR | LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => {
                    if on == LookupIteratorState::ACCESSOR {
                        let accessors = LookupIterator::get_accessors(own_lookup.raw());
                        if is_accessor_info(accessors.deref_object()) {
                            if own_lookup.is_read_only() {
                                return Self::write_to_read_only_property(own_lookup, value, should_throw);
                            }
                            return Self::set_property_with_accessor(
                                own_lookup,
                                cast::<AccessorInfo, Self, _, _>(accessors),
                                value,
                                should_throw,
                            );
                        }
                    }
                    return Self::redefine_incompatible_property(
                        isolate,
                        DirectHandle::from_direct_handle_name(it.get_name()),
                        value,
                        should_throw,
                    );
                }
                LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                    unreachable!();
                }
                LookupIteratorState::DATA => {
                    if own_lookup.is_read_only() {
                        return Self::write_to_read_only_property(own_lookup, value, should_throw);
                    }
                    return Self::set_data_property(own_lookup, value);
                }
                LookupIteratorState::INTERCEPTOR | LookupIteratorState::JSPROXY => {
                    let mut desc = PropertyDescriptor::new();
                    let owned = JSReceiver::get_own_property_descriptor(own_lookup, desc.p());
                    maybe_return!(owned, nothing::<bool>());
                    if !owned.from_just() {
                        // |own_lookup| might become outdated at this point anyway.
                        // TODO(leszeks): Remove this restart since we don't really use the
                        // lookup iterator after this.
                        own_lookup.restart();
                        if !Self::check_contextual_store_to_js_global_object(own_lookup, should_throw) {
                            return nothing::<bool>();
                        }
                        return JSReceiver::create_data_property_property_key(
                            isolate,
                            receiver,
                            it.get_key(),
                            value,
                            should_throw,
                        );
                    }
                    if PropertyDescriptor::is_accessor_descriptor(desc.p()) || !desc.writable() {
                        return Self::redefine_incompatible_property(
                            isolate,
                            DirectHandle::from_direct_handle_name(it.get_name()),
                            value,
                            should_throw,
                        );
                    }
                    let mut value_desc = PropertyDescriptor::new();
                    value_desc.set_value(cast::<JSAny, Self, _, _>(value));
                    return JSReceiver::define_own_property(
                        isolate,
                        receiver,
                        DirectHandle::from_direct_handle_name(it.get_name()),
                        value_desc.p(),
                        should_throw,
                    );
                }
                LookupIteratorState::NOT_FOUND => {
                    if !Self::check_contextual_store_to_js_global_object(own_lookup, should_throw) {
                        return nothing::<bool>();
                    }
                    return Self::add_data_property(
                        own_lookup,
                        value,
                        NONE,
                        should_throw,
                        store_origin,
                        EnforceDefineSemantics::Set,
                    );
                }
                LookupIteratorState::WASM_OBJECT => {
                    return_failure!(
                        it.isolate(),
                        ShouldThrow::ThrowOnError,
                        new_type_error(MessageTemplate::WasmObjectsAreOpaque)
                    );
                }
                LookupIteratorState::MODULE_NAMESPACE => {
                    let mut desc = PropertyDescriptor::new();
                    let owned = JSReceiver::get_own_property_descriptor(own_lookup, desc.p());
                    maybe_return!(owned, nothing::<bool>());
                    if !owned.from_just() {
                        // Property not found on namespace (non-exported key).
                        // Spec: OrdinarySetWithOwnDescriptor step 2.d.ii calls
                        // create_data_property(Receiver, P, V), which invokes
                        // Receiver.[[define_own_property]] ->
                        // JSModuleNamespace::define_own_property
                        // -> throws RedefineDisallowed type_error.
                        // We shortcut to redefine_incompatible_property for the same result.
                        return Self::redefine_incompatible_property(
                            isolate,
                            DirectHandle::from_direct_handle_name(it.get_name()),
                            value,
                            should_throw,
                        );
                    }
                    if PropertyDescriptor::is_accessor_descriptor(desc.p()) || !desc.writable() {
                        return Self::redefine_incompatible_property(
                            isolate,
                            DirectHandle::from_direct_handle_name(it.get_name()),
                            value,
                            should_throw,
                        );
                    }
                    // Module namespace [[GetOwnProperty]] returns writable: true for
                    // initialized exports. So this define_own_property path is reached for
                    // normal exports. define_own_property dispatches to
                    // JSModuleNamespace::define_own_property which validates that the
                    // new value equals the current value (non-configurable property
                    // constraint) and throws type_error (RedefineDisallowed) when it
                    // doesn't match.
                    let mut value_desc = PropertyDescriptor::new();
                    value_desc.set_value(cast::<JSAny, Self, _, _>(value));
                    return JSReceiver::define_own_property(
                        isolate,
                        receiver,
                        DirectHandle::from_direct_handle_name(it.get_name()),
                        value_desc.p(),
                        should_throw,
                    );
                }
                LookupIteratorState::TRANSITION => {
                    unreachable!();
                }
            }
            own_lookup.next();
        }
    }

    pub unsafe fn cannot_create_property(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<JSAny, Handle<JSAny>>,
        name: DirectHandle<Self, Handle<Self>>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
            return just(false);
        } else {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error_with_3_args_object_direct_handle(
                            MessageTemplate::StrictCannotCreateProperty,
                            name,
                            Self::type_of(isolate, DirectHandle::from_direct_handle_js_any(receiver)),
                            receiver,
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
    }

    pub unsafe fn write_to_read_only_property(
        it: Ptr<LookupIterator>,
        value: DirectHandle<Self, Handle<Self>>,
        maybe_should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        let should_throw = get_should_throw(it.isolate(), maybe_should_throw);
        if it.is_found()
            && !matches!(it.state(), LookupIteratorState::STRING_LOOKUP_START_OBJECT)
            && !it.holder_is_receiver()
        {
            // "Override mistake" attempted, record a use count to track this per
            // v8:8175
            let feature: UseCounterFeature = if matches!(should_throw, ShouldThrow::ThrowOnError) {
                UseCounterFeature::AttemptOverrideReadOnlyOnPrototypeStrict
            } else {
                UseCounterFeature::AttemptOverrideReadOnlyOnPrototypeSloppy
            };
            it.isolate().count_usage(feature);
        }
        Self::write_to_read_only_property_isolate(
            it.isolate(),
            it.get_receiver(),
            DirectHandle::from_direct_handle_name(it.get_name()),
            value,
            should_throw,
        )
    }

    pub unsafe fn write_to_read_only_property_isolate(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<JSAny, Handle<JSAny>>,
        name: DirectHandle<Self, Handle<Self>>,
        value: DirectHandle<Self, Handle<Self>>,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        if matches!(should_throw, ShouldThrow::DontThrow) {
            return just(false);
        } else {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error_with_3_args_object_direct_handle(
                            MessageTemplate::StrictReadOnlyProperty,
                            name,
                            Self::type_of(isolate, DirectHandle::from_direct_handle_js_any(receiver)),
                            receiver,
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
    }

    pub unsafe fn redefine_incompatible_property(
        isolate: Ptr<Isolate>,
        name: DirectHandle<Self, Handle<Self>>,
        value: DirectHandle<Self, Handle<Self>>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        return_failure!(
            isolate,
            get_should_throw(isolate, should_throw),
            new_type_error_with_args_object_direct_handle(MessageTemplate::RedefineDisallowed, name)
        );
    }

    pub unsafe fn set_data_property(it: Ptr<LookupIterator>, value: DirectHandle<Self, Handle<Self>>) -> Maybe<bool> {
        let isolate = it.isolate();
        // DCHECK_IMPLIES(is_js_proxy(*it->get_receiver()), it->GetName()->is_any_private_name());
        // DCHECK_IMPLIES(!it->is_element() && it->GetName()->is_any_private_name(), it->state() == LookupIterator::DATA);
        let receiver = cast::<JSReceiver, JSAny, _, DirectHandle<JSReceiver>>(it.get_receiver());
        // Store on the holder which may be hidden behind the receiver.
        rt::dcheck!(it.holder_is_receiver_or_hidden_prototype());
        let mut to_assign = value;
        // Convert the incoming value to a number for storing into typed arrays.
        if it.is_element()
            && is_js_object_heap_object(receiver.deref().base)
            && cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(receiver.deref())
                .has_typed_array_or_rab_gsab_typed_array_elements()
        {
            let receiver_ta = cast::<JSTypedArray, JSReceiver, _, DirectHandle<JSTypedArray>>(receiver);
            let elements_kind = cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(receiver.deref()).get_elements_kind();
            if is_bigint_typed_array_elements_kind(elements_kind) {
                if !BigInt::from_object_direct_handle(isolate, value).to_bigint(to_assign.p()) {
                    rt::dcheck!(isolate.has_exception());
                    return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                }
                if receiver_ta.is_detached_or_out_of_bounds() || it.index() >= receiver_ta.get_length() {
                    return just(true);
                }
            } else if !is_number(value.deref_object()) && !is_undefined_object(value.deref_object()) {
                if !Self::to_number_object_direct_handle(isolate, value).to_number(to_assign.p()) {
                    rt::dcheck!(isolate.has_exception());
                    return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                }
                if receiver_ta.is_detached_or_out_of_bounds() || it.index() >= receiver_ta.get_length() {
                    return just(true);
                }
            }
        }
        // DCHECK(!is_wasm_object(*receiver));
        // Possibly migrate to the most up-to-date map that will be able to store
        // |value| under it->name().
        it.prepare_for_data_property(to_assign);
        // Write the property value.
        it.write_data_value(to_assign, false);
        just(true)
    }

    pub unsafe fn add_data_property(
        it: Ptr<LookupIterator>,
        value: DirectHandle<Self, Handle<Self>>,
        attributes: PropertyAttributes,
        should_throw: Maybe<ShouldThrow>,
        store_origin: StoreOrigin,
        semantics: EnforceDefineSemantics,
    ) -> Maybe<bool> {
        if !is_js_receiver(it.get_receiver().deref().base) {
            return Self::cannot_create_property(
                it.isolate(),
                it.get_receiver(),
                DirectHandle::from_direct_handle_name(it.get_name()),
                should_throw,
            );
        }
        // Private symbols should be installed on JSProxy using
        // JSProxy::set_private_symbol.
        if is_js_proxy(it.get_receiver().deref().base) && it.get_name().is_private_internal() {
            return_failure_2!(
                it.isolate(),
                get_should_throw(it.isolate(), should_throw),
                new_type_error(MessageTemplate::ProxyPrivate)
            );
        }
        rt::dcheck!(!matches!(it.state(), LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND));
        let receiver = it.get_store_target::<JSReceiver, Handle_2<JSReceiver>>();
        // DCHECK_IMPLIES(is_js_proxy(*receiver), it->GetName()->is_any_private_name());
        // DCHECK_IMPLIES(is_js_proxy(*receiver), it->state() == LookupIterator::NOT_FOUND);
        // If the receiver is a JSGlobalProxy, store on the prototype (JSGlobalObject)
        // instead. If the prototype is Null, the proxy is detached.
        if is_js_global_proxy_heap_object(receiver.deref().base) {
            return just(true);
        }
        let isolate = it.isolate();
        if it.extending_non_extensible(receiver) {
            // DCHECK(!it->GetName()->is_private_brand());
            if is_wasm_object_heap_object(receiver.deref().base) {
                return_failure!(
                    it.isolate(),
                    ShouldThrow::ThrowOnError,
                    new_type_error(MessageTemplate::WasmObjectsAreOpaque)
                );
            }
            return_failure!(
                isolate,
                get_should_throw(it.isolate(), should_throw),
                new_type_error_with_args_name_direct_handle(
                    (if matches!(semantics, EnforceDefineSemantics::Define) {
                        MessageTemplate::DefineDisallowed
                    } else {
                        MessageTemplate::ObjectNotExtensible
                    }),
                    it.get_name()
                )
            );
        }
        if it.is_element_with_object(receiver.deref()) {
            if is_js_array_heap_object(receiver.deref().base) {
                let array = cast::<JSArray, JSReceiver, _, DirectHandle<JSArray>>(receiver);
                if JSArray::would_change_read_only_length(array, it.array_index()) {
                    if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
                        return just(false);
                    } else {
                        isolate.throw(
                            TaggedObject::from_tagged_impl(
                                isolate
                                    .factory()
                                    .new_type_error_with_3_args_internalized_string(
                                        MessageTemplate::StrictReadOnlyProperty,
                                        isolate.factory().length_string(),
                                        Self::type_of(isolate, DirectHandle::from_direct_handle_js_array(array)),
                                        array,
                                    )
                                    .deref()
                                    .base
                                    .base,
                            ),
                            Ptr::null(),
                            false,
                        );
                        return nothing::<bool>();
                    }
                }
            }
            let receiver_obj = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(receiver);
            maybe_return!(
                JSObject::add_data_element(isolate, receiver_obj, it.array_index(), value, attributes),
                nothing::<bool>()
            );
            JSObject::validate_elements(isolate, receiver_obj.deref());
            return just(true);
        }
        Self::transition_and_write_data_property(it, value, attributes, should_throw, store_origin)
    }

    pub unsafe fn transition_and_write_data_property(
        it: Ptr<LookupIterator>,
        value: DirectHandle<Self, Handle<Self>>,
        attributes: PropertyAttributes,
        should_throw: Maybe<ShouldThrow>,
        store_origin: StoreOrigin,
    ) -> Maybe<bool> {
        let receiver = it.get_store_target::<Union<JSObject, JSProxy>, Handle<Union<JSObject, JSProxy>>>();
        it.update_protector(MaybeDirectHandle::new(), MaybeDirectHandle::new());
        // Migrate to the most up-to-date map that will be able to store |value|
        // under it->name() with |attributes|.
        it.prepare_transition_to_data_property(receiver, value, attributes, store_origin);
        rt::dcheck!(matches!(it.state(), LookupIteratorState::TRANSITION));
        // Apply the transitions -- this can fail if there are too many properties.
        let transitioned = it.apply_transition_to_data_property(receiver, should_throw);
        if !transitioned.from_maybe(Ptr::to(&mut false)) {
            return transitioned;
        }
        // Write the property value.
        it.write_data_value(value, true);
        just(true)
    }

    pub unsafe fn share_slow_direct_handle(
        isolate: Ptr<Isolate>,
        value: DirectHandle<HeapObject>,
        throw_if_cannot_be_shared: ShouldThrow,
    ) -> MaybeDirectHandle<Self> {
        // Use Object::share() if value might already be shared.
        // DCHECK(!is_shared(*value));
        let mut publish_guard = rt::room!(SharedObjectSafePublishGuard);
        let _publish_guard = rt::guard(publish_guard.p());
        if is_string_heap_object(value.deref_heap_object()) {
            return MaybeDirectHandle::from_direct_handle_string(String::share_direct_handle(
                isolate,
                cast::<String, HeapObject, _, _>(value),
            ));
        }
        if is_heap_number_heap_object(value.deref_heap_object()) {
            let bits = cast::<HeapNumber, HeapObject, _, Tagged<HeapNumber>>(value.deref_heap_object()).value_as_bits();
            return MaybeDirectHandle::from_handle::<HeapNumber, _>(
                isolate.factory().new_heap_number_from_bits::<{ AllocationType::SharedOld as u8 }, Isolate>(bits),
            );
        }
        if matches!(throw_if_cannot_be_shared, ShouldThrow::ThrowOnError) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_heap_object_direct_handle(MessageTemplate::CannotBeShared, value)
            );
        }
        MaybeDirectHandle::new()
    }

    pub unsafe fn share_slow_handle(
        isolate: Ptr<Isolate>,
        value: Handle_2<HeapObject>,
        throw_if_cannot_be_shared: ShouldThrow,
    ) -> MaybeHandle<Self> {
        // Use Object::share() if value might already be shared.
        // DCHECK(!is_shared(*value));
        let mut publish_guard = rt::room!(SharedObjectSafePublishGuard);
        let _publish_guard = rt::guard(publish_guard.p());
        if is_string_heap_object(value.deref_heap_object()) {
            return MaybeHandle::from_handle(String::share_handle(isolate, cast::<String, HeapObject, _, _>(value)));
        }
        if is_heap_number_heap_object(value.deref_heap_object()) {
            let bits = cast::<HeapNumber, HeapObject, _, Tagged<HeapNumber>>(value.deref_heap_object()).value_as_bits();
            return MaybeHandle::from_handle(
                isolate.factory().new_heap_number_from_bits::<{ AllocationType::SharedOld as u8 }, Isolate>(bits),
            );
        }
        if matches!(throw_if_cannot_be_shared, ShouldThrow::ThrowOnError) {
            throw_new_error_4!(
                isolate,
                new_type_error_with_args_heap_object_handle(MessageTemplate::CannotBeShared, value)
            );
        }
        MaybeHandle::new()
    }
}

pub unsafe fn append_unique_callbacks(
    isolate: Ptr<Isolate>,
    callbacks: DirectHandle<ArrayList>,
    array: DirectHandle<FixedArray>,
    mut valid_descriptors: i32,
) -> i32 {
    let nof_callbacks = *Ptr::to(&mut callbacks.ulength()).value_move();
    // Fill in new callback descriptors.  Process the callbacks from
    // back to front so that the last callback with a given name takes
    // precedence over previously added callbacks with that name.
    // DCHECK_LE(nof_callbacks, MAX_INT);
    let mut i = (nof_callbacks as i32).wrapping_sub(1);
    while i >= 0 {
        let entry = <DirectHandle<AccessorInfo>>::with_object(
            cast::<AccessorInfo, Object, _, Tagged<AccessorInfo>>(callbacks.get(i as u32)),
            isolate,
        );
        let key = <DirectHandle<Name>>::with_object(cast::<Name, Name, _, Tagged<Name>>(entry.name()), isolate);
        // DCHECK(is_unique_name(*key));
        // Check if a descriptor with this name already exists before writing.
        if !FixedArrayAppender::contains(key, entry, valid_descriptors, array) {
            FixedArrayAppender::insert(key, entry, valid_descriptors, array);
            valid_descriptors = valid_descriptors.wrapping_add(1);
        }
        i -= 1;
    }
    valid_descriptors
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayAppender {
    pub _empty: u8,
}

impl FixedArrayAppender {
    #[inline]
    pub unsafe fn contains(
        key: DirectHandle<Name>,
        entry: DirectHandle<AccessorInfo>,
        valid_descriptors: i32,
        array: DirectHandle<FixedArray>,
    ) -> bool {
        for i in 0..valid_descriptors {
            if key
                .deref()
                .base
                .base
                .eq(cast::<AccessorInfo, Object, _, Tagged<AccessorInfo>>(array.get(i as u32)).name().base.base)
            {
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn insert(
        key: DirectHandle<Name>,
        entry: DirectHandle<AccessorInfo>,
        valid_descriptors: i32,
        array: DirectHandle<FixedArray>,
    ) {
        array.set_value(
            valid_descriptors as u32,
            TaggedObject::from_tagged_impl(entry.deref().base.base),
            DEFAULT_MODE,
        );
    }
}

impl AccessorInfo {
    /// Append all descriptors to the array that are not already there.
    /// Return number added.
    pub unsafe fn append_unique(
        isolate: Ptr<Isolate>,
        descriptors: DirectHandle<Object, Handle<Object>>,
        array: DirectHandle<FixedArray>,
        valid_descriptors: i32,
    ) -> i32 {
        let callbacks = cast::<ArrayList, Object, _, DirectHandle<ArrayList>>(descriptors);
        // DCHECK_GE(array->ulength().value(), callbacks->ulength().value() + static_cast<uint32_t>(valid_descriptors));
        append_unique_callbacks(isolate, callbacks, array, valid_descriptors)
    }
}

impl JSProxy {
    pub unsafe fn revoke(proxy: DirectHandle<Self>) {
        let isolate = Isolate::Current();
        // If this fails then some Proxy allocation code path that created
        // revocable Proxies didn't set the bit correctly.
        check!(
            <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(proxy.flags() as u32),
            c"JSProxy::IsRevocableBit::decode(proxy->flags())"
        );
        // https://tc39.es/ecma262/#sec-proxy-revocation-functions
        if !proxy.is_revoked() {
            // 5. Set p.[[ProxyTarget]] to null.
            proxy.set_target(
                TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).null_value()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // 6. Set p.[[ProxyHandler]] to null.
            proxy.set_handler(
                TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).null_value()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        // DCHECK(proxy->is_revoked());
    }

    /// https://tc39.es/ecma262/#sec-isarray.  NOT to be confused with %_IsArray.
    pub unsafe fn is_array(mut proxy: DirectHandle<Self>) -> Maybe<bool> {
        let isolate = Isolate::Current();
        let mut object = cast::<JSReceiver, Self, _, DirectHandle<JSReceiver>>(proxy);
        for _ in 0..Self::MAX_ITERATION_LIMIT {
            proxy = cast::<Self, JSReceiver, _, DirectHandle<Self>>(object);
            if proxy.is_revoked() {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_string_handle(
                                MessageTemplate::ProxyRevoked,
                                isolate.factory().new_string_from_ascii_checked(c"IsArray".p(), AllocationType::Young),
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return nothing::<bool>();
            }
            object = direct_handle_tagged::<JSReceiver, _, Handle_2<JSReceiver>>(
                cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(proxy.target()),
                isolate,
            );
            if is_js_array_heap_object(object.deref().base) {
                return just(true);
            }
            if !is_js_proxy_heap_object(object.deref().base) {
                return just(false);
            }
        }
        // Too deep recursion, throw a range_error.
        isolate.stack_overflow();
        nothing::<bool>()
    }

    /// ES6 9.5.7
    pub unsafe fn has_property(
        isolate: Ptr<Isolate>,
        proxy: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        // DCHECK(!name->is_any_private());
        stack_check!(isolate, nothing::<bool>());
        // 1. (Assert)
        // 2. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(proxy.handler().base.base),
            isolate,
        );
        // 3. If handler is null, throw a TypeError exception.
        // 4. Assert: Type(handler) is Object.
        if proxy.is_revoked() {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error_with_args_internalized_string(
                            MessageTemplate::ProxyRevoked,
                            isolate.factory().has_string(),
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
        // 5. Let target be the value of the [[ProxyTarget]] internal slot of O.
        let target = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(proxy.target()),
            isolate,
        );
        // 6. Let trap be ? GetMethod(handler, "has").
        let mut trap = DirectHandle::<Object, Handle<Object>>::new();
        if !Object::get_method(
            isolate,
            cast::<JSReceiver, Object, _, _>(handler),
            DirectHandle::from_handle_internalized_string(isolate.factory().has_string()),
        )
        .to_direct_handle_ptr(trap.p())
        {
            rt::dcheck!(isolate.has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        // 7. If trap is undefined, then
        if is_undefined_object(trap.deref_object()) {
            // 7a. Return target.[[HasProperty]](P).
            return JSReceiver::has_property_isolate(isolate, target, name);
        }
        // 8. Let booleanTrapResult be ToBoolean(? Call(trap, handler, «target, P»)).
        let mut trap_result_obj = DirectHandle::<Object, Handle<Object>>::new();
        let mut args: [DirectHandle<Object, Handle<Object>>; 2] = [
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(target),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(name),
        ];
        assign_return_on_exception_5!(
            trap_result_obj.p(),
            Execution::call(isolate, trap, handler, vector_of_2(args.p()).to_vector())
        );
        let boolean_trap_result = Object::boolean_value(trap_result_obj.deref_object(), isolate);
        // 9. If booleanTrapResult is false, then:
        if !boolean_trap_result {
            maybe_return!(Self::check_has_trap(isolate, name, target), nothing::<bool>());
        }
        // 10. Return booleanTrapResult.
        just_copy(boolean_trap_result)
    }

    /// This function never returns false.
    /// It returns either true or throws.
    pub unsafe fn check_has_trap(
        isolate: Ptr<Isolate>,
        name: DirectHandle<Name>,
        target: DirectHandle<JSReceiver>,
    ) -> Maybe<bool> {
        // 9a. Let targetDesc be ? target.[[GetOwnProperty]](P).
        let mut target_desc = PropertyDescriptor::new();
        let target_found = JSReceiver::get_own_property_descriptor_isolate(
            isolate,
            target,
            DirectHandle::from_direct_handle_name(name),
            target_desc.p(),
        );
        maybe_return!(target_found, nothing::<bool>());
        // 9b. If targetDesc is not undefined, then:
        if target_found.from_just() {
            // 9b i. If targetDesc.[[Configurable]] is false, throw a type_error
            //       exception.
            if !target_desc.configurable() {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_name_direct_handle(MessageTemplate::ProxyHasNonConfigurable, name)
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return nothing::<bool>();
            }
            // 9b ii. Let extensibleTarget be ? IsExtensible(target).
            let extensible_target = JSReceiver::is_extensible(isolate, target);
            maybe_return!(extensible_target, nothing::<bool>());
            // 9b iii. If extensibleTarget is false, throw a type_error exception.
            if !extensible_target.from_just() {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_name_direct_handle(MessageTemplate::ProxyHasNonExtensible, name)
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return nothing::<bool>();
            }
        }
        just(true)
    }

    /// ES6 9.5.9
    pub unsafe fn set_property(
        proxy: DirectHandle<Self>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        receiver: DirectHandle<JSAny, Handle<JSAny>>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        // DCHECK(!name->is_any_private());
        let isolate = Isolate::Current();
        stack_check!(isolate, nothing::<bool>());
        let factory = isolate.factory();
        let trap_name = <DirectHandle<String>>::from_handle_internalized_string(factory.set_string_2());
        if proxy.is_revoked() {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    factory
                        .new_type_error_with_args_string_direct_handle(MessageTemplate::ProxyRevoked, trap_name)
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
        let target = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(proxy.target()),
            isolate,
        );
        let handler = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(proxy.handler()),
            isolate,
        );
        let mut trap = DirectHandle::<Object, Handle<Object>>::new();
        if !Object::get_method(isolate, handler, DirectHandle::from_direct_handle(trap_name))
            .to_direct_handle_ptr(trap.p())
        {
            rt::dcheck!(isolate.has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        if is_undefined_object(trap.deref_object()) {
            rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
            rt::local!(
                it = LookupIterator::construct_with_key_and_lookup_start_object(
                    isolate,
                    receiver,
                    *key,
                    DirectHandle::from_direct_handle_js_receiver(target),
                    LookupIteratorConfiguration::DEFAULT
                )
            );
            return Object::set_super_property(it, value, StoreOrigin::MaybeKeyed, should_throw);
        }
        let mut trap_result = DirectHandle::<Object, Handle<Object>>::new();
        let mut args: [DirectHandle<Object, Handle<Object>>; 4] = [
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(target),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(name),
            value,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(receiver),
        ];
        assign_return_on_exception_5!(
            trap_result.p(),
            Execution::call(
                isolate,
                trap,
                DirectHandle::from_direct_handle_js_receiver(handler),
                vector_of_2(args.p()).to_vector()
            )
        );
        if !Object::boolean_value(trap_result.deref_object(), isolate) {
            return_failure!(
                isolate,
                get_should_throw(isolate, should_throw),
                new_type_error_with_2_args_name_string(MessageTemplate::ProxyTrapReturnedFalsishFor, trap_name, name)
            );
        }
        let result = Self::check_get_set_trap_result(isolate, name, target, value, AccessKind::Set);
        if result.is_null() {
            return nothing::<bool>();
        }
        just(true)
    }

    /// ES6 9.5.10 (when passed LanguageMode::kSloppy)
    pub unsafe fn delete_property_or_element(
        proxy: DirectHandle<Self>,
        name: DirectHandle<Name>,
        language_mode: LanguageMode,
    ) -> Maybe<bool> {
        // DCHECK(!name->is_any_private());
        let should_throw: ShouldThrow =
            if is_sloppy(language_mode) { ShouldThrow::DontThrow } else { ShouldThrow::ThrowOnError };
        let isolate = Isolate::Current();
        stack_check!(isolate, nothing::<bool>());
        let factory = isolate.factory();
        let trap_name = <DirectHandle<String>>::from_handle_internalized_string(factory.delete_property_string());
        if proxy.is_revoked() {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    factory
                        .new_type_error_with_args_string_direct_handle(MessageTemplate::ProxyRevoked, trap_name)
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
        let target = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(proxy.target()),
            isolate,
        );
        let handler = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(proxy.handler()),
            isolate,
        );
        let mut trap = DirectHandle::<Object, Handle<Object>>::new();
        if !Object::get_method(isolate, handler, DirectHandle::from_direct_handle(trap_name))
            .to_direct_handle_ptr(trap.p())
        {
            rt::dcheck!(isolate.has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        if is_undefined_object(trap.deref_object()) {
            return JSReceiver::delete_property_or_element(isolate, target, name, language_mode);
        }
        let mut trap_result = DirectHandle::<Object, Handle<Object>>::new();
        let mut args: [DirectHandle<Object, Handle<Object>>; 2] = [
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(target),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(name),
        ];
        assign_return_on_exception_5!(
            trap_result.p(),
            Execution::call(
                isolate,
                trap,
                DirectHandle::from_direct_handle_js_receiver(handler),
                vector_of_2(args.p()).to_vector()
            )
        );
        if !Object::boolean_value(trap_result.deref_object(), isolate) {
            return_failure!(
                isolate,
                should_throw,
                new_type_error_with_2_args_name_string(MessageTemplate::ProxyTrapReturnedFalsishFor, trap_name, name)
            );
        }
        // Enforce the invariant.
        Self::check_delete_trap(isolate, name, target)
    }

    /// ES6 9.5.10
    pub unsafe fn check_delete_trap(
        isolate: Ptr<Isolate>,
        name: DirectHandle<Name>,
        target: DirectHandle<JSReceiver>,
    ) -> Maybe<bool> {
        // 10. Let targetDesc be ? target.[[GetOwnProperty]](P).
        let mut target_desc = PropertyDescriptor::new();
        let target_found = JSReceiver::get_own_property_descriptor_isolate(
            isolate,
            target,
            DirectHandle::from_direct_handle_name(name),
            target_desc.p(),
        );
        maybe_return!(target_found, nothing::<bool>());
        // 11. If targetDesc is undefined, return true.
        if target_found.from_just() {
            // 12. If targetDesc.[[Configurable]] is false, throw a TypeError exception.
            if !target_desc.configurable() {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_name_direct_handle(
                                MessageTemplate::ProxyDeletePropertyNonConfigurable,
                                name,
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return nothing::<bool>();
            }
            // 13. Let extensibleTarget be ? IsExtensible(target).
            let extensible_target = JSReceiver::is_extensible(isolate, target);
            maybe_return!(extensible_target, nothing::<bool>());
            // 14. If extensibleTarget is false, throw a TypeError exception.
            if !extensible_target.from_just() {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_name_direct_handle(
                                MessageTemplate::ProxyDeletePropertyNonExtensible,
                                name,
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return nothing::<bool>();
            }
        }
        just(true)
    }

    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        target: DirectHandle<Object, Handle<Object>>,
        handler: DirectHandle<Object, Handle<Object>>,
        revocable: bool,
    ) -> MaybeDirectHandle<Self> {
        if !is_js_receiver(target.deref_object()) {
            throw_new_error!(isolate, new_type_error(MessageTemplate::ProxyNonObject));
        }
        if !is_js_receiver(handler.deref_object()) {
            throw_new_error!(isolate, new_type_error(MessageTemplate::ProxyNonObject));
        }
        MaybeDirectHandle::from_handle::<Self, _>(isolate.factory().new_js_proxy(
            cast::<JSReceiver, Object, _, _>(target),
            cast::<JSReceiver, Object, _, _>(handler),
            revocable,
        ))
    }

    pub unsafe fn get_property_attributes(it: Ptr<LookupIterator>) -> Maybe<u32> {
        let mut desc = PropertyDescriptor::new();
        let found = Self::get_own_property_descriptor(
            it.isolate(),
            it.get_holder::<Self, Handle_2<Self>>(),
            it.get_name(),
            desc.p(),
        );
        maybe_return!(found, nothing::<PropertyAttributes>());
        if !found.from_just() {
            return just(ABSENT);
        }
        just(desc.to_attributes())
    }
}

/// TODO(jkummerow): Consider unification with FastAsArrayLength() in
/// accessors.cc.
pub unsafe fn property_key_to_array_length(value: DirectHandle<Object, Handle<Object>>, length: Ptr<u32>) -> bool {
    rt::dcheck!(is_number(value.deref_object()) || is_name(value.deref_object()));
    if Object::to_array_length(value.deref_object(), length) {
        return true;
    }
    if is_string(value.deref_object()) {
        return cast::<String, Object, _, Tagged<String>>(value.deref_object()).as_array_index(length);
    }
    false
}

pub unsafe fn property_key_to_array_index(index_obj: DirectHandle<Object, Handle<Object>>, output: Ptr<u32>) -> bool {
    property_key_to_array_length(index_obj, output) && *output != MAX_UINT32
}

impl JSArray {
    /// ES6 9.4.2.1
    pub unsafe fn define_own_property(
        isolate: Ptr<Isolate>,
        o: DirectHandle<Self>,
        mut name: DirectHandle<Object, Handle<Object>>,
        desc: Ptr<PropertyDescriptor>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        if is_name(name.deref_object()) {
            name = DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(
                isolate.factory().internalize_name_name_2(cast::<Name, Object, _, _>(name)),
            );
        }
        // 1. Assert: IsPropertyKey(P) is true. ("P" is |name|.)
        // 2. If P is "length", then:
        if name.deref_object().eq(ReadOnlyRoots::from_isolate(isolate).length_string().base.base.base) {
            // 2a. Return ArraySetLength(A, Desc).
            return Self::array_set_length(isolate, o, desc, should_throw);
        }
        // 3. Else if P is an array index, then:
        let mut index: u32 = 0;
        if property_key_to_array_index(name, index.p()) {
            // 3a. Let oldLenDesc be OrdinaryGetOwnProperty(A, "length").
            let mut old_len_desc = PropertyDescriptor::new();
            JSReceiver::get_own_property_descriptor_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_array(o),
                DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
                old_len_desc.p(),
            );
            // 3b. (Assert)
            // DCHECK(success.from_just());
            // 3c. Let oldLen be oldLenDesc.[[Value]].
            let mut old_len: u32 = 0;
            check!(
                Object::to_array_length(old_len_desc.value().deref().base, old_len.p()),
                c"Object::ToArrayLength(*old_len_desc.value(), &old_len)"
            );
            // 3d. Let index be ToUint32(P).
            // (Already done above.)
            // 3e. (Assert)
            // 3f. If index >= oldLen and oldLenDesc.[[Writable]] is false,
            //     return false.
            if index >= old_len && old_len_desc.has_writable() && !old_len_desc.writable() {
                return_failure!(
                    isolate,
                    get_should_throw(isolate, should_throw),
                    new_type_error_with_args_object_direct_handle(MessageTemplate::DefineDisallowed, name)
                );
            }
            // 3g. Let succeeded be OrdinaryDefineOwnProperty(A, P, Desc).
            let mut succeeded = JSReceiver::ordinary_define_own_property(
                isolate,
                DirectHandle::from_direct_handle_js_array(o),
                name,
                desc,
                should_throw,
            );
            // 3h. Assert: succeeded is not an abrupt completion.
            //     In our case, if should_throw == kThrowOnError, it can be!
            // 3i. If succeeded is false, return false.
            if succeeded.is_nothing() || !succeeded.from_just() {
                return succeeded;
            }
            // 3j. If index >= oldLen, then:
            if index >= old_len {
                // 3j i. Set oldLenDesc.[[Value]] to index + 1.
                old_len_desc.set_value(DirectHandle::from_handle_number(
                    isolate.factory().new_number_from_uint_young(index.wrapping_add(1)),
                ));
                // 3j ii. Let succeeded be
                //        ordinary_define_own_property(A, "length", oldLenDesc).
                succeeded = JSReceiver::ordinary_define_own_property(
                    isolate,
                    DirectHandle::from_direct_handle_js_array(o),
                    DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
                    old_len_desc.p(),
                    should_throw,
                );
                // 3j iii. Assert: succeeded is true.
                // DCHECK(succeeded.from_just());
            }
            // 3k. Return true.
            return just(true);
        }
        // 4. Return OrdinaryDefineOwnProperty(A, P, Desc).
        JSReceiver::ordinary_define_own_property(
            isolate,
            DirectHandle::from_direct_handle_js_array(o),
            name,
            desc,
            should_throw,
        )
    }

    /// Part of ES6 9.4.2.4 ArraySetLength.
    pub unsafe fn anything_to_array_length(
        isolate: Ptr<Isolate>,
        length_object: DirectHandle<Object, Handle<Object>>,
        output: Ptr<u32>,
    ) -> bool {
        // Fast path: check numbers and strings that can be converted directly
        // and unobservably.
        if Object::to_array_length(length_object.deref_object(), output) {
            return true;
        }
        if is_string(length_object.deref_object())
            && cast::<String, Object, _, DirectHandle<String>>(length_object).as_array_index(output)
        {
            return true;
        }
        // Slow path: follow steps in ES6 9.4.2.4 "ArraySetLength".
        // 3. Let newLen be ToUint32(Desc.[[Value]]).
        let mut uint32_v = DirectHandle::<Number, Handle<Number>>::new();
        if !Object::to_uint32_isolate(isolate, length_object).to_handle_direct_handle_ptr(uint32_v.p()) {
            // 4. ReturnIfAbrupt(newLen).
            return false;
        }
        // 5. Let numberLen be ToNumber(Desc.[[Value]]).
        let mut number_v = DirectHandle::<Number, Handle<Number>>::new();
        if !Object::to_number_object_direct_handle(isolate, length_object).to_handle_direct_handle_ptr(number_v.p()) {
            // 6. ReturnIfAbrupt(newLen).
            return false;
        }
        // 7. If newLen != numberLen, throw a RangeError exception.
        if Object::number_value(uint32_v.deref()) != Object::number_value(number_v.deref()) {
            let exception = DirectHandle::<Object, Handle<Object>>::from_handle_js_object(
                isolate.factory().new_range_error(MessageTemplate::InvalidArrayLength),
            );
            isolate.throw(exception.deref_object(), Ptr::null(), false);
            return false;
        }
        check!(Object::to_array_length(uint32_v.deref().base, output), c"Object::ToArrayLength(*uint32_v, output)");
        true
    }

    /// ES6 9.4.2.4
    pub unsafe fn array_set_length(
        isolate: Ptr<Isolate>,
        a: DirectHandle<Self>,
        desc: Ptr<PropertyDescriptor>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        // 1. If the [[Value]] field of Desc is absent, then
        if !desc.has_value() {
            // 1a. Return OrdinaryDefineOwnProperty(A, "length", Desc).
            return JSReceiver::ordinary_define_own_property(
                isolate,
                DirectHandle::from_direct_handle_js_array(a),
                DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
                desc,
                should_throw,
            );
        }
        // 2. Let newLenDesc be a copy of Desc.
        // (Actual copying is not necessary.)
        let new_len_desc = desc;
        // 3. - 7. Convert Desc.[[Value]] to newLen.
        let mut new_len: u32 = 0;
        if !Self::anything_to_array_length(isolate, DirectHandle::from_handle_js_any(desc.value()), new_len.p()) {
            rt::dcheck!(isolate.has_exception());
            return nothing::<bool>();
        }
        // 8. Set newLenDesc.[[Value]] to newLen.
        // (Done below, if needed.)
        // 9. Let oldLenDesc be OrdinaryGetOwnProperty(A, "length").
        let mut old_len_desc = PropertyDescriptor::new();
        let mut success = JSReceiver::get_own_property_descriptor_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_array(a),
            DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
            old_len_desc.p(),
        );
        // 10. (Assert)
        // DCHECK(success.from_just());
        // 11. Let oldLen be oldLenDesc.[[Value]].
        let mut old_len: u32 = 0;
        check!(
            Object::to_array_length(old_len_desc.value().deref().base, old_len.p()),
            c"Object::ToArrayLength(*old_len_desc.value(), &old_len)"
        );
        // 12. If newLen >= oldLen, then
        if new_len >= old_len {
            // 8. Set newLenDesc.[[Value]] to newLen.
            // 12a. Return OrdinaryDefineOwnProperty(A, "length", newLenDesc).
            new_len_desc
                .set_value(DirectHandle::from_handle_number(isolate.factory().new_number_from_uint_young(new_len)));
            return JSReceiver::ordinary_define_own_property(
                isolate,
                DirectHandle::from_direct_handle_js_array(a),
                DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
                new_len_desc,
                should_throw,
            );
        }
        // 13. If oldLenDesc.[[Writable]] is false, return false.
        // Also handle the {configurable: true} and enumerable changes
        // since we later use JSArray::set_length instead of
        // ordinary_define_own_property to change the length,
        // and it doesn't have access to the descriptor anymore.
        if !old_len_desc.writable()
            || new_len_desc.configurable()
            || (new_len_desc.has_enumerable() && old_len_desc.enumerable() != new_len_desc.enumerable())
        {
            return_failure!(
                isolate,
                get_should_throw(isolate, should_throw),
                new_type_error_with_args_internalized_string(
                    MessageTemplate::RedefineDisallowed,
                    isolate.factory().length_string()
                )
            );
        }
        // 14. If newLenDesc.[[Writable]] is absent or has the value true,
        // let newWritable be true.
        let mut new_writable = false;
        if !new_len_desc.has_writable() || new_len_desc.writable() {
            new_writable = true;
        } else {
            // 15. Else,
            // 15a. Need to defer setting the [[Writable]] attribute to false in case
            //      any elements cannot be deleted.
            // 15b. Let newWritable be false. (It's initialized as "false" anyway.)
            // 15c. Set newLenDesc.[[Writable]] to true.
            // (Not needed.)
        }
        // Most of steps 16 through 19 is implemented by JSArray::set_length.
        maybe_return!(Self::set_length_isolate(isolate, a, new_len), nothing::<bool>());
        // Steps 19d-ii, 20.
        if !new_writable {
            let mut readonly = PropertyDescriptor::new();
            readonly.set_writable(false);
            success = JSReceiver::ordinary_define_own_property(
                isolate,
                DirectHandle::from_direct_handle_js_array(a),
                DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
                readonly.p(),
                should_throw,
            );
            // DCHECK(success.from_just());
        }
        let mut actual_new_len: u32 = 0;
        check!(
            Object::to_array_length(a.length().base, actual_new_len.p()),
            c"Object::ToArrayLength(a->length(), &actual_new_len)"
        );
        // Steps 19d-v, 21. Return false if there were non-deletable elements.
        let result = actual_new_len == new_len;
        if !result {
            return_failure!(
                isolate,
                get_should_throw(isolate, should_throw),
                new_type_error_with_2_args_js_array(
                    MessageTemplate::StrictCannotDeleteProperty,
                    isolate.factory().new_number_from_uint_young(actual_new_len.wrapping_sub(1)),
                    a
                )
            );
        }
        just_copy(result)
    }
}

impl JSProxy {
    /// ES6 9.5.6
    pub unsafe fn define_own_property(
        isolate: Ptr<Isolate>,
        proxy: DirectHandle<Self>,
        key: DirectHandle<Object, Handle<Object>>,
        desc: Ptr<PropertyDescriptor>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        stack_check!(isolate, nothing::<bool>());
        if is_symbol(key.deref_object())
            && Name::is_private_internal(&cast::<Symbol, Object, _, DirectHandle<Symbol>>(key))
        {
            return Self::set_private_symbol(isolate, proxy, cast::<Symbol, Object, _, _>(key), desc, should_throw);
        }
        let trap_name =
            <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().define_property_string());
        // 1. Assert: IsPropertyKey(P) is true.
        rt::dcheck!(is_name(key.deref_object()) || is_number(key.deref_object()));
        // 2. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(proxy.handler().base.base),
            isolate,
        );
        // 3. If handler is null, throw a TypeError exception.
        // 4. Assert: Type(handler) is Object.
        if proxy.is_revoked() {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error_with_args_string_direct_handle(MessageTemplate::ProxyRevoked, trap_name)
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
        // 5. Let target be the value of the [[ProxyTarget]] internal slot of O.
        let target = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(proxy.target()),
            isolate,
        );
        // 6. Let trap be ? GetMethod(handler, "defineProperty").
        let mut trap = DirectHandle::<Object, Handle<Object>>::new();
        if !Object::get_method(
            isolate,
            cast::<JSReceiver, Object, _, _>(handler),
            DirectHandle::from_direct_handle(trap_name),
        )
        .to_direct_handle_ptr(trap.p())
        {
            rt::dcheck!(isolate.has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        // 7. If trap is undefined, then:
        if is_undefined_object(trap.deref_object()) {
            // 7a. Return target.[[DefineOwnProperty]](P, Desc).
            return JSReceiver::define_own_property(isolate, target, key, desc, should_throw);
        }
        // 8. Let descObj be FromPropertyDescriptor(Desc).
        let desc_obj = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(desc.to_object(isolate));
        // 9. Let booleanTrapResult be
        //    ToBoolean(? Call(trap, handler, «target, P, descObj»)).
        let property_name: DirectHandle<Name> = if is_name(key.deref_object()) {
            cast::<Name, Object, _, DirectHandle<Name>>(key)
        } else {
            <DirectHandle<Name>>::from_handle(cast::<Name, String, _, Handle_2<Name>>(
                isolate.factory().number_to_string_with_number(key, NumberCacheMode::Both),
            ))
        };
        // Do not leak private property names.
        // DCHECK(!property_name->is_any_private());
        let mut trap_result_obj = DirectHandle::<Object, Handle<Object>>::new();
        let mut args: [DirectHandle<Object, Handle<Object>>; 3] = [
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(target),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(property_name),
            desc_obj,
        ];
        assign_return_on_exception_5!(
            trap_result_obj.p(),
            Execution::call(isolate, trap, handler, vector_of_2(args.p()).to_vector())
        );
        // 10. If booleanTrapResult is false, return false.
        if !Object::boolean_value(trap_result_obj.deref_object(), isolate) {
            return_failure!(
                isolate,
                get_should_throw(isolate, should_throw),
                new_type_error_with_2_args_name_string(
                    MessageTemplate::ProxyTrapReturnedFalsishFor,
                    trap_name,
                    property_name
                )
            );
        }
        // 11. Let targetDesc be ? target.[[GetOwnProperty]](P).
        let mut target_desc = PropertyDescriptor::new();
        let target_found = JSReceiver::get_own_property_descriptor_isolate(isolate, target, key, target_desc.p());
        maybe_return!(target_found, nothing::<bool>());
        // 12. Let extensibleTarget be ? IsExtensible(target).
        let maybe_extensible = JSReceiver::is_extensible(isolate, target);
        maybe_return!(maybe_extensible, nothing::<bool>());
        let extensible_target = maybe_extensible.from_just();
        // 13. If Desc has a [[Configurable]] field and if Desc.[[Configurable]]
        //     is false, then:
        // 13a. Let settingConfigFalse be true.
        // 14. Else let settingConfigFalse be false.
        let setting_config_false = desc.has_configurable() && !desc.configurable();
        // 15. If targetDesc is undefined, then
        if !target_found.from_just() {
            // 15a. If extensibleTarget is false, throw a TypeError exception.
            if !extensible_target {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_name_direct_handle(
                                MessageTemplate::ProxyDefinePropertyNonExtensible,
                                property_name,
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return nothing::<bool>();
            }
            // 15b. If settingConfigFalse is true, throw a TypeError exception.
            if setting_config_false {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_name_direct_handle(
                                MessageTemplate::ProxyDefinePropertyNonConfigurable,
                                property_name,
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return nothing::<bool>();
            }
        } else {
            // 16. Else targetDesc is not undefined,
            // 16a. If IsCompatiblePropertyDescriptor(extensibleTarget, Desc,
            //      targetDesc) is false, throw a type_error exception.
            let valid = JSReceiver::is_compatible_property_descriptor(
                isolate,
                extensible_target,
                desc,
                target_desc.p(),
                property_name,
                just(ShouldThrow::DontThrow),
            );
            maybe_return!(valid, nothing::<bool>());
            if !valid.from_just() {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_name_direct_handle(
                                MessageTemplate::ProxyDefinePropertyIncompatible,
                                property_name,
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return nothing::<bool>();
            }
            // 16b. If settingConfigFalse is true and targetDesc.[[Configurable]] is
            //      true, throw a type_error exception.
            if setting_config_false && target_desc.configurable() {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_name_direct_handle(
                                MessageTemplate::ProxyDefinePropertyNonConfigurable,
                                property_name,
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return nothing::<bool>();
            }
            // 16c. If IsDataDescriptor(targetDesc) is true,
            // targetDesc.[[Configurable]] is
            //       false, and targetDesc.[[Writable]] is true, then
            if PropertyDescriptor::is_data_descriptor(target_desc.p())
                && !target_desc.configurable()
                && target_desc.writable()
            {
                // 16c i. If Desc has a [[Writable]] field and Desc.[[Writable]] is false,
                // throw a type_error exception.
                if desc.has_writable() && !desc.writable() {
                    isolate.throw(
                        TaggedObject::from_tagged_impl(
                            isolate
                                .factory()
                                .new_type_error_with_args_name_direct_handle(
                                    MessageTemplate::ProxyDefinePropertyNonConfigurableWritable,
                                    property_name,
                                )
                                .deref()
                                .base
                                .base,
                        ),
                        Ptr::null(),
                        false,
                    );
                    return nothing::<bool>();
                }
            }
        }
        // 17. Return true.
        just(true)
    }

    pub unsafe fn set_private_symbol(
        isolate: Ptr<Isolate>,
        proxy: DirectHandle<Self>,
        private_name: DirectHandle<Symbol>,
        desc: Ptr<PropertyDescriptor>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        // Despite the generic name, this can only add private data properties.
        if !PropertyDescriptor::is_data_descriptor(desc) || desc.to_attributes() != DONT_ENUM {
            return_failure_2!(
                isolate,
                get_should_throw(isolate, should_throw),
                new_type_error(MessageTemplate::ProxyPrivate)
            );
        }
        // DCHECK(proxy->map()->is_dictionary_map());
        let value = DirectHandle::<Object, Handle<Object>>::from_handle(if desc.has_value() {
            Handle::<Object>::from_handle_js_any(desc.value())
        } else {
            cast::<Object, Undefined, _, Handle<Object>>(isolate.factory().undefined_value())
        });
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_proxy(proxy),
                DirectHandle::from_direct_handle_symbol(private_name),
                DirectHandle::from_direct_handle_js_proxy(proxy),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        if it.is_found() {
            rt::dcheck!(matches!(it.state(), LookupIteratorState::DATA));
            rt::dcheck!(DONT_ENUM == it.property_attributes());
            // We are not tracking constness for private symbols added to JSProxy
            // objects.
            rt::dcheck!(matches!(it.property_details().constness(), PropertyConstness::Mutable));
            it.write_data_value(value, false);
            return just(true);
        }
        let details =
            PropertyDetails::with_kind_and_constness(PropertyKind::Data, DONT_ENUM, PropertyConstness::Mutable, 0);
        let dict = <DirectHandle<NameDictionary>>::with_object(proxy.property_dictionary(), isolate);
        let mut result = <DirectHandle<NameDictionary>>::new();
        if !BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add::<
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            BaseShape<DirectHandle<Name>>,
            BaseDictionaryShape<DirectHandle<Name>>,
            NameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_DETAILS_INDEX },
            { MAX_CAPACITY },
        >(isolate, dict, DirectHandle::from_direct_handle_symbol(private_name), value, details, Ptr::null())
        .to(result.p())
        {
            rt::dcheck!(isolate.has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        if !dict.is_identical_to_direct_handle(result) {
            proxy.set_properties(TaggedUnion::from_tagged(result.deref()));
        }
        just(true)
    }

    /// ES6 9.5.5
    pub unsafe fn get_own_property_descriptor(
        isolate: Ptr<Isolate>,
        proxy: DirectHandle<Self>,
        name: DirectHandle<Name>,
        desc: Ptr<PropertyDescriptor>,
    ) -> Maybe<bool> {
        // DCHECK(!name->is_any_private());
        stack_check!(isolate, nothing::<bool>());
        let trap_name = <DirectHandle<String>>::from_handle_internalized_string(
            isolate.factory().get_own_property_descriptor_string(),
        );
        // 1. (Assert)
        // 2. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(proxy.handler().base.base),
            isolate,
        );
        // 3. If handler is null, throw a TypeError exception.
        // 4. Assert: Type(handler) is Object.
        if proxy.is_revoked() {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error_with_args_string_direct_handle(MessageTemplate::ProxyRevoked, trap_name)
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
        // 5. Let target be the value of the [[ProxyTarget]] internal slot of O.
        let target = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(proxy.target()),
            isolate,
        );
        // 6. Let trap be ? GetMethod(handler, "getOwnPropertyDescriptor").
        let mut trap = DirectHandle::<Object, Handle<Object>>::new();
        if !Object::get_method(
            isolate,
            cast::<JSReceiver, Object, _, _>(handler),
            DirectHandle::from_direct_handle(trap_name),
        )
        .to_direct_handle_ptr(trap.p())
        {
            rt::dcheck!(isolate.has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        // 7. If trap is undefined, then
        if is_undefined_object(trap.deref_object()) {
            // 7a. Return target.[[GetOwnProperty]](P).
            return JSReceiver::get_own_property_descriptor_isolate(
                isolate,
                target,
                DirectHandle::from_direct_handle_name(name),
                desc,
            );
        }
        // 8. Let trapResultObj be ? Call(trap, handler, «target, P»).
        let mut trap_result_obj = Handle::<JSAny>::new();
        let mut args: [DirectHandle<Object, Handle<Object>>; 2] = [
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(target),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(name),
        ];
        if !cast::<JSAny, Object, _, MaybeHandle<JSAny>>(Execution::call(
            isolate,
            trap,
            handler,
            vector_of_2(args.p()).to_vector(),
        ))
        .to_2(trap_result_obj.p())
        {
            rt::dcheck!(isolate.has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        // 9. If Type(trapResultObj) is neither Object nor Undefined, throw a
        //    type_error exception.
        if !is_js_receiver(trap_result_obj.deref().base) && !is_undefined_object(trap_result_obj.deref().base) {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error_with_args_name_direct_handle(
                            MessageTemplate::ProxyGetOwnPropertyDescriptorInvalid,
                            name,
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
        // 10. Let targetDesc be ? target.[[GetOwnProperty]](P).
        let mut target_desc = PropertyDescriptor::new();
        let found = JSReceiver::get_own_property_descriptor_isolate(
            isolate,
            target,
            DirectHandle::from_direct_handle_name(name),
            target_desc.p(),
        );
        maybe_return!(found, nothing::<bool>());
        // 11. If trapResultObj is undefined, then
        if is_undefined_object(trap_result_obj.deref().base) {
            // 11a. If targetDesc is undefined, return undefined.
            if !found.from_just() {
                return just(false);
            }
            // 11b. If targetDesc.[[Configurable]] is false, throw a TypeError
            //      exception.
            if !target_desc.configurable() {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_name_direct_handle(
                                MessageTemplate::ProxyGetOwnPropertyDescriptorUndefined,
                                name,
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return nothing::<bool>();
            }
            // 11c. Let extensibleTarget be ? IsExtensible(target).
            let extensible_target = JSReceiver::is_extensible(isolate, target);
            maybe_return!(extensible_target, nothing::<bool>());
            // 11d. (Assert)
            // 11e. If extensibleTarget is false, throw a TypeError exception.
            if !extensible_target.from_just() {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_name_direct_handle(
                                MessageTemplate::ProxyGetOwnPropertyDescriptorNonExtensible,
                                name,
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return nothing::<bool>();
            }
            // 11f. Return undefined.
            return just(false);
        }
        // 12. Let extensibleTarget be ? IsExtensible(target).
        let extensible_target = JSReceiver::is_extensible(isolate, target);
        maybe_return!(extensible_target, nothing::<bool>());
        // 13. Let resultDesc be ? ToPropertyDescriptor(trapResultObj).
        if !PropertyDescriptor::to_property_descriptor(isolate, trap_result_obj, desc) {
            rt::dcheck!(isolate.has_exception());
            return nothing::<bool>();
        }
        // 14. Call CompletePropertyDescriptor(resultDesc).
        PropertyDescriptor::complete_property_descriptor(isolate, desc);
        // 15. Let valid be IsCompatiblePropertyDescriptor (extensibleTarget,
        //     resultDesc, targetDesc).
        let valid = JSReceiver::is_compatible_property_descriptor(
            isolate,
            extensible_target.from_just(),
            desc,
            target_desc.p(),
            name,
            just(ShouldThrow::DontThrow),
        );
        maybe_return!(valid, nothing::<bool>());
        // 16. If valid is false, throw a TypeError exception.
        if !valid.from_just() {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error_with_args_name_direct_handle(
                            MessageTemplate::ProxyGetOwnPropertyDescriptorIncompatible,
                            name,
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
        // 17. If resultDesc.[[Configurable]] is false, then
        if !desc.configurable() {
            // 17a. If targetDesc is undefined or targetDesc.[[Configurable]] is true:
            if target_desc.is_empty() || target_desc.configurable() {
                // 17a i. Throw a type_error exception.
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_name_direct_handle(
                                MessageTemplate::ProxyGetOwnPropertyDescriptorNonConfigurable,
                                name,
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return nothing::<bool>();
            }
            // 17b. If resultDesc has a [[Writable]] field and resultDesc.[[Writable]]
            // is false, then
            if desc.has_writable() && !desc.writable() {
                // 17b i. If targetDesc.[[Writable]] is true, throw a type_error exception.
                if target_desc.writable() {
                    isolate.throw(
                        TaggedObject::from_tagged_impl(
                            isolate
                                .factory()
                                .new_type_error_with_args_name_direct_handle(
                                    MessageTemplate::ProxyGetOwnPropertyDescriptorNonConfigurableWritable,
                                    name,
                                )
                                .deref()
                                .base
                                .base,
                        ),
                        Ptr::null(),
                        false,
                    );
                    return nothing::<bool>();
                }
            }
        }
        // 18. Return resultDesc.
        just(true)
    }

    /// ES6 9.5.4 (when passed kDontThrow)
    pub unsafe fn prevent_extensions(proxy: DirectHandle<Self>, should_throw: ShouldThrow) -> Maybe<bool> {
        let isolate = Isolate::Current();
        stack_check!(isolate, nothing::<bool>());
        let factory = isolate.factory();
        let trap_name = <DirectHandle<String>>::from_handle_internalized_string(factory.prevent_extensions_string());
        if proxy.is_revoked() {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    factory
                        .new_type_error_with_args_string_direct_handle(MessageTemplate::ProxyRevoked, trap_name)
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
        let target = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(proxy.target()),
            isolate,
        );
        let handler = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(proxy.handler()),
            isolate,
        );
        let mut trap = DirectHandle::<Object, Handle<Object>>::new();
        if !Object::get_method(isolate, handler, DirectHandle::from_direct_handle(trap_name))
            .to_direct_handle_ptr(trap.p())
        {
            rt::dcheck!(isolate.has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        if is_undefined_object(trap.deref_object()) {
            return JSReceiver::prevent_extensions(isolate, target, should_throw);
        }
        let mut trap_result = DirectHandle::<Object, Handle<Object>>::new();
        let mut args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(target)];
        assign_return_on_exception_5!(
            trap_result.p(),
            Execution::call(
                isolate,
                trap,
                DirectHandle::from_direct_handle_js_receiver(handler),
                vector_of_2(args.p()).to_vector()
            )
        );
        if !Object::boolean_value(trap_result.deref_object(), isolate) {
            return_failure!(
                isolate,
                should_throw,
                new_type_error_with_args_string_direct_handle(MessageTemplate::ProxyTrapReturnedFalsish, trap_name)
            );
        }
        // Enforce the invariant.
        let target_result = JSReceiver::is_extensible(isolate, target);
        maybe_return!(target_result, nothing::<bool>());
        if target_result.from_just() {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    factory.new_type_error(MessageTemplate::ProxyPreventExtensionsExtensible).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
        just(true)
    }

    /// ES6 9.5.3
    pub unsafe fn is_extensible(proxy: DirectHandle<Self>) -> Maybe<bool> {
        let isolate = Isolate::Current();
        stack_check!(isolate, nothing::<bool>());
        let factory = isolate.factory();
        let trap_name = <DirectHandle<String>>::from_handle_internalized_string(factory.is_extensible_string());
        if proxy.is_revoked() {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    factory
                        .new_type_error_with_args_string_direct_handle(MessageTemplate::ProxyRevoked, trap_name)
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
        let target = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(proxy.target()),
            isolate,
        );
        let handler = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(proxy.handler()),
            isolate,
        );
        let mut trap = DirectHandle::<Object, Handle<Object>>::new();
        if !Object::get_method(isolate, handler, DirectHandle::from_direct_handle(trap_name))
            .to_direct_handle_ptr(trap.p())
        {
            rt::dcheck!(isolate.has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        if is_undefined_object(trap.deref_object()) {
            return JSReceiver::is_extensible(isolate, target);
        }
        let mut trap_result = DirectHandle::<Object, Handle<Object>>::new();
        let mut args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(target)];
        assign_return_on_exception_5!(
            trap_result.p(),
            Execution::call(
                isolate,
                trap,
                DirectHandle::from_direct_handle_js_receiver(handler),
                vector_of_2(args.p()).to_vector()
            )
        );
        // Enforce the invariant.
        let target_result = JSReceiver::is_extensible(isolate, target);
        maybe_return!(target_result, nothing::<bool>());
        if target_result.from_just() != Object::boolean_value(trap_result.deref_object(), isolate) {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    factory
                        .new_type_error_with_args_boolean(
                            MessageTemplate::ProxyIsExtensibleInconsistent,
                            factory.to_boolean(target_result.from_just()),
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
        target_result
    }
}

impl DescriptorArray {
    /// If `replace_source` is true, the caller guarantees that `desc` will be
    /// replaced by the returned DescriptorArray, allowing `desc`'s lookup table
    /// to be reused and removed from `desc`.
    pub unsafe fn copy_up_to(
        isolate: Ptr<Isolate>,
        desc: DirectHandle<Self>,
        enumeration_index: i32,
        slack: i32,
        replace_source: bool,
    ) -> DirectHandle<Self> {
        Self::copy_up_to_add_attributes(isolate, desc, enumeration_index, NONE, slack, replace_source)
    }

    pub unsafe fn copy_up_to_add_attributes(
        isolate: Ptr<Isolate>,
        source_handle: DirectHandle<Self>,
        enumeration_index: i32,
        attributes: PropertyAttributes,
        slack: i32,
        replace_source: bool,
    ) -> DirectHandle<Self> {
        if enumeration_index.wrapping_add(slack) == 0 {
            return DirectHandle::from_handle(isolate.factory().empty_descriptor_array());
        }
        let size = enumeration_index;
        let copy_handle =
            <DirectHandle<Self>>::from_handle(Self::allocate_isolate(isolate, size, slack, AllocationType::Young));
        let source = source_handle.deref();
        let copy = copy_handle.deref();
        if attributes != NONE {
            let range = InternalIndexRange::new(size as usize);
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let i = begin.deref();
                let value_or_field_type = source.get_value(i);
                let key = source.get_key(i);
                let mut details = source.get_details(i);
                // Bulk attribute changes never affect private properties.
                if !key.is_any_private() {
                    let mut mask = DONT_DELETE as i32 | DONT_ENUM as i32;
                    // READ_ONLY is an invalid attribute for JS setters/getters.
                    let mut heap_object = TaggedHeapObject::new();
                    if !matches!(details.kind(), PropertyKind::Accessor)
                        || !(value_or_field_type.get_heap_object_if_strong_weak(heap_object.p())
                            && is_accessor_pair_heap_object(heap_object))
                    {
                        mask |= READ_ONLY as i32;
                    }
                    details = details.copy_add_attributes(attributes & mask as PropertyAttributes);
                }
                copy.set_name(i, key, value_or_field_type, details);
                begin.inc();
            }
        } else {
            let range = InternalIndexRange::new(size as usize);
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let i = begin.deref();
                copy.copy_from(i, source);
                begin.inc();
            }
        }
        if source.number_of_descriptors() as i32 != enumeration_index {
            copy.sort();
        }
        copy_handle
    }

    pub unsafe fn is_equal_up_to(&self, desc: Tagged<Self>, nof_descriptors: i32) -> bool {
        let range = InternalIndexRange::new(nof_descriptors as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            if self.get_key(i).base.base.ne(desc.get_key(i).base.base) || self.get_value(i).ne(desc.get_value(i).base) {
                return false;
            }
            let details = self.get_details(i);
            let other_details = desc.get_details(i);
            if details.kind() != other_details.kind()
                || details.location() != other_details.location()
                || !details.representation().equals(other_details.representation())
            {
                return false;
            }
            begin.inc();
        }
        true
    }
}

impl PrototypeUsers {
    pub unsafe fn add(
        isolate: Ptr<Isolate>,
        mut array: Handle_2<WeakArrayList>,
        value: DirectHandle<Map>,
        assigned_index: Ptr<i32>,
    ) -> Handle_2<WeakArrayList> {
        let length = *Ptr::to(&mut array.length()).value_move();
        if length == 0 {
            // Uninitialized WeakArrayList; need to initialize empty_slot_index.
            array = WeakArrayList::ensure_space(isolate, array, (Self::FIRST_INDEX + 1) as u32, AllocationType::Young);
            Self::set_empty_slot_index(array.deref(), Self::NO_EMPTY_SLOTS_MARKER);
            array.set_maybe_object(
                Self::FIRST_INDEX as u32,
                TaggedUnion::from_tagged_weak(make_weak(value.deref())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            array.set_length((Self::FIRST_INDEX + 1) as u32);
            if !assigned_index.is_null() {
                *assigned_index.m() = Self::FIRST_INDEX;
            }
            return array;
        }
        // If the array has unfilled space at the end, use it.
        if !array.is_full() {
            array.set_maybe_object(
                length,
                TaggedUnion::from_tagged_weak(make_weak(value.deref())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            array.set_length(length.wrapping_add(1));
            if !assigned_index.is_null() {
                *assigned_index.m() = length as i32;
            }
            return array;
        }
        // If there are empty slots, use one of them.
        let mut empty_slot = Smi::to_int(TaggedObject::from_tagged_impl(Self::empty_slot_index(array.deref()).base));
        if empty_slot == Self::NO_EMPTY_SLOTS_MARKER {
            // GCs might have cleared some references, rescan the array for empty slots.
            Self::scan_for_empty_slots(array.deref());
            empty_slot = Smi::to_int(TaggedObject::from_tagged_impl(Self::empty_slot_index(array.deref()).base));
        }
        if empty_slot != Self::NO_EMPTY_SLOTS_MARKER {
            rt::dcheck!(empty_slot >= Self::FIRST_INDEX);
            check_lt!(
                empty_slot as u32,
                *Ptr::to(&mut array.length()).value_move(),
                c"static_cast<uint32_t>(empty_slot) < array->length().value()"
            );
            let next_empty_slot = array.get(empty_slot as u32).to_smi().value();
            array.set_maybe_object(
                empty_slot as u32,
                TaggedUnion::from_tagged_weak(make_weak(value.deref())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            if !assigned_index.is_null() {
                *assigned_index.m() = empty_slot;
            }
            Self::set_empty_slot_index(array.deref(), next_empty_slot);
            return array;
            // DCHECK_EQ(empty_slot, NO_EMPTY_SLOTS_MARKER);
        }
        // Array full and no empty slots. Grow the array.
        array = WeakArrayList::ensure_space(isolate, array, length.wrapping_add(1), AllocationType::Young);
        array.set_maybe_object(
            length,
            TaggedUnion::from_tagged_weak(make_weak(value.deref())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        array.set_length(length.wrapping_add(1));
        if !assigned_index.is_null() {
            *assigned_index.m() = length as i32;
        }
        array
    }

    pub unsafe fn scan_for_empty_slots(array: Tagged<WeakArrayList>) {
        let array_len = *Ptr::to(&mut array.length()).value_move();
        for i in Self::FIRST_INDEX as u32..array_len {
            if array.get(i).is_cleared_weak() {
                Self::mark_slot_empty(array, i as i32);
            }
        }
    }

    pub unsafe fn compact(
        array: DirectHandle<WeakArrayList>,
        heap: Ptr<Heap>,
        callback: Option<unsafe fn(usize, i32, i32)>,
        allocation: AllocationType,
    ) -> Tagged<WeakArrayList> {
        let array_len = *Ptr::to(&mut array.length()).value_move();
        if array_len == 0 {
            return array.deref();
        }
        let new_length = (Self::FIRST_INDEX as u32).wrapping_add(array.count_live_weak_references());
        if new_length == array_len {
            return array.deref();
        }
        let new_array = <DirectHandle<WeakArrayList>>::from_handle(WeakArrayList::ensure_space(
            heap.isolate(),
            Handle_2::from_handle_read_only(handle::<_, Handle<ReadOnly<WeakArrayList>>>(
                ReadOnlyRoots::from_heap(heap).empty_weak_array_list(),
                heap.isolate(),
            )),
            new_length,
            allocation,
        ));
        // Allocation might have caused GC and turned some of the elements into
        // cleared weak heap objects. Count the number of live objects again.
        let mut copy_to = Self::FIRST_INDEX as u32;
        for i in Self::FIRST_INDEX as u32..array_len {
            let element = array.get(i);
            let mut value = TaggedHeapObject::new();
            if element.get_heap_object_if_weak_weak(value.p()) {
                rt::known(callback)(rt::same_bytes(value), i as i32, copy_to as i32);
                new_array.set_maybe_object(copy_to, element, WriteBarrierMode::UPDATE_WRITE_BARRIER);
                copy_to = copy_to.wrapping_add(1);
                // DCHECK(element.IsCleared() || element.is_smi());
            }
        }
        new_array.set_length(copy_to);
        Self::set_empty_slot_index(new_array.deref(), Self::NO_EMPTY_SLOTS_MARKER);
        new_array.deref()
    }
}

impl DescriptorArray {
    /// Allocates a DescriptorArray, but returns the singleton
    /// empty descriptor array object if number_of_descriptors is 0.
    pub unsafe fn allocate_isolate(
        isolate: Ptr<Isolate>,
        nof_descriptors: i32,
        slack: i32,
        allocation: AllocationType,
    ) -> Handle_2<Self> {
        // V8_ENABLE_DESCRIPTOR_ARRAY_LOOKUP_TABLE
        if nof_descriptors.wrapping_add(slack) == 0 {
            isolate.factory().empty_descriptor_array()
        } else {
            isolate.factory().new_descriptor_array::<Isolate>(nof_descriptors, slack, allocation)
        }
    }

    pub unsafe fn allocate_local_isolate(
        isolate: Ptr<LocalIsolate>,
        nof_descriptors: i32,
        slack: i32,
        allocation: AllocationType,
    ) -> Handle_2<Self> {
        // V8_ENABLE_DESCRIPTOR_ARRAY_LOOKUP_TABLE
        if nof_descriptors.wrapping_add(slack) == 0 {
            isolate.factory().empty_descriptor_array()
        } else {
            isolate.factory().new_descriptor_array::<LocalIsolate>(nof_descriptors, slack, allocation)
        }
    }

    pub unsafe fn initialize(
        &self,
        empty_enum_cache: Tagged<EnumCache>,
        undefined_value: TaggedHeapObject,
        nof_descriptors: i32,
        slack: i32,
    ) {
        rt::dcheck!(nof_descriptors >= 0);
        rt::dcheck!(slack >= 0);
        rt::dcheck!(nof_descriptors.wrapping_add(slack) <= MAX_NUMBER_OF_DESCRIPTORS);
        self.set_number_of_all_descriptors(nof_descriptors.wrapping_add(slack) as i16, RELEASE_STORE);
        self.set_number_of_descriptors(nof_descriptors as i16);
        self.set_enum_cache(empty_enum_cache, WriteBarrierMode::SKIP_WRITE_BARRIER);
        self.set_flags(DescriptorArrayFlags::new().with_fast_iterable(FastIterableState::Unknown), RELAXED_STORE);
        memset_tagged_slot_base(self.get_descriptor_slot(0).base, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object(undefined_value), (self.number_of_all_descriptors() as i32 * Self::ENTRY_SIZE) as usize);
    }

    pub unsafe fn clear_enum_cache(&self) {
        self.set_enum_cache(
            Tagged::from_tagged_read_only(get_read_only_roots().empty_enum_cache()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    pub unsafe fn replace(&self, index: InternalIndex, descriptor: Ptr<Descriptor>) {
        descriptor.set_sorted_key_index(self.get_sorted_key_index(index.as_int()));
        self.set(index, descriptor);
        // Resetting the fast iterable state is bottlenecked in set_key().
        rt::dcheck!(!matches!(self.fast_iterable(), FastIterableState::JsonFast));
    }

    pub unsafe fn initialize_or_change_enum_cache(
        descriptors: DirectHandle<Self>,
        isolate: Ptr<Isolate>,
        keys: DirectHandle<FixedArray>,
        indices: DirectHandle<FixedArray>,
        allocation_if_initialize: AllocationType,
    ) {
        let mut enum_cache = descriptors.enum_cache();
        if enum_cache.base.base.eq(ReadOnlyRoots::from_isolate(isolate).empty_enum_cache().base.base.base) {
            enum_cache = isolate.factory().new_enum_cache(keys, indices, allocation_if_initialize).deref();
            descriptors.set_enum_cache(enum_cache, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            enum_cache.set_keys(keys.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            enum_cache.set_indices(indices.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }

    pub unsafe fn sort_impl(&self, len: i32) {
        rt::dcheck!(len == self.number_of_descriptors() as i32);
        // In-place heap sort.
        // Reset sorting since the descriptor array might contain invalid pointers.
        for i in 0..len {
            self.set_sorted_key(i, i);
        }
        // Bottom-up max-heap construction.
        // Index of the last node with children.
        let mut max_parent_index = len / 2 - 1;
        let mut i = max_parent_index;
        while i >= 0 {
            let mut parent_index = i;
            let parent_hash = self.get_sorted_key(i).hash();
            while parent_index <= max_parent_index {
                let mut child_index: i32 = 2i32.wrapping_mul(parent_index).wrapping_add(1);
                let mut child_hash = self.get_sorted_key(child_index).hash();
                if child_index.wrapping_add(1) < len {
                    let right_child_hash = self.get_sorted_key(child_index.wrapping_add(1)).hash();
                    if right_child_hash > child_hash {
                        child_index = child_index.wrapping_add(1);
                        child_hash = right_child_hash;
                    }
                }
                if child_hash <= parent_hash {
                    break;
                }
                self.swap_sorted_keys(parent_index, child_index);
                // Now element at child_index could be < its children.
                parent_index = child_index; // parent_hash remains correct.
            }
            i -= 1;
        }
        // Extract elements and create sorted array.
        let mut i = len.wrapping_sub(1);
        while i > 0 {
            // Put max element at the back of the array.
            self.swap_sorted_keys(0, i);
            // Shift down the new top element.
            let mut parent_index: i32 = 0;
            let parent_hash = self.get_sorted_key(parent_index).hash();
            max_parent_index = i / 2 - 1;
            while parent_index <= max_parent_index {
                let mut child_index = parent_index.wrapping_mul(2).wrapping_add(1);
                let mut child_hash = self.get_sorted_key(child_index).hash();
                if child_index.wrapping_add(1) < i {
                    let right_child_hash = self.get_sorted_key(child_index.wrapping_add(1)).hash();
                    if right_child_hash > child_hash {
                        child_index = child_index.wrapping_add(1);
                        child_hash = right_child_hash;
                    }
                }
                if child_hash <= parent_hash {
                    break;
                }
                self.swap_sorted_keys(parent_index, child_index);
                parent_index = child_index;
            }
            i -= 1;
        }
        // DCHECK(IsSortedNoDuplicates());
    }

    pub unsafe fn check_name_collision_during_insertion(
        &self,
        desc: Ptr<Descriptor>,
        desc_hash: u32,
        insertion_index: i32,
    ) {
        rt::dcheck!(insertion_index >= 0);
        rt::dcheck!(insertion_index <= self.number_of_all_descriptors() as i32);
        if insertion_index <= 0 {
            return;
        }
        let mut i = insertion_index;
        while i > 0 {
            let current_key = self.get_sorted_key(i - 1);
            if current_key.hash() != desc_hash {
                return;
            }
            check!(current_key.base.base.ne(desc.get_key().deref().base.base), c"current_key != *desc->GetKey()");
            i -= 1;
        }
    }
}

impl AccessorPair {
    pub unsafe fn copy(isolate: Ptr<Isolate>, pair: DirectHandle<Self>) -> DirectHandle<Self> {
        let copy = <DirectHandle<Self>>::from_handle(isolate.factory().new_accessor_pair());
        let raw_src = pair.deref();
        let raw_copy = copy.deref();
        raw_copy.set_getter(raw_src.getter(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        raw_copy.set_setter(raw_src.setter(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        copy
    }

    /// Note: Returns undefined if the component is not set.
    pub unsafe fn get_component(
        isolate: Ptr<Isolate>,
        native_context: DirectHandle<NativeContext>,
        accessor_pair: DirectHandle<Self>,
        component: AccessorComponent,
    ) -> Handle<JSAny> {
        let accessor = Handle::<Object>::with_object_object(accessor_pair.get(component), isolate);
        if is_function_template_info(accessor.deref_object()) {
            // TODO(v8:5962): pass the right name here: "get "/"set " + prop.
            let function = ApiNatives::instantiate_function_native_context(
                isolate,
                native_context,
                DirectHandle::from_handle(cast::<FunctionTemplateInfo, Object, _, Handle_2<FunctionTemplateInfo>>(
                    accessor,
                )),
                MaybeDirectHandle::new(),
            )
            .to_handle_checked();
            accessor_pair.set(component, TaggedObject::from_tagged_impl(function.deref().base.base), RELEASE_STORE);
            return Handle::from_handle(function);
        }
        if is_null_object(accessor.deref_object()) {
            return Handle::from_handle(isolate.factory().undefined_value());
        }
        cast::<JSAny, Object, _, _>(accessor)
    }
}

impl Name {
    /// Return a string version of this name that is converted according to the
    /// rules described in ES6 section 9.2.11.
    pub unsafe fn to_function_name(isolate: Ptr<Isolate>, name: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        if is_string_heap_object(name.deref().base) {
            return MaybeDirectHandle::from_direct_handle(cast::<String, Self, _, DirectHandle<String>>(name));
        }
        // ES6 section 9.2.11 SetFunctionName, step 4.
        let description = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(cast::<Symbol, Self, _, DirectHandle<Symbol>>(name).description().base.base),
            isolate,
        );
        if is_undefined_object(description.deref_object()) {
            return MaybeDirectHandle::from_handle::<InternalizedString, _>(isolate.factory().empty_string());
        }
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        builder.append_character(b'[');
        builder.append_string_string(cast::<String, Object, _, _>(description));
        builder.append_character(b']');
        builder.finish(ShouldThrow::ThrowOnError)
    }

    pub unsafe fn to_function_name_with_prefix(
        isolate: Ptr<Isolate>,
        name: DirectHandle<Self>,
        prefix: DirectHandle<String>,
    ) -> MaybeDirectHandle<String> {
        let mut name_string = <DirectHandle<String>>::new();
        assign_return_on_exception!(name_string.p(), Self::to_function_name(isolate, name));
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        builder.append_string_string(prefix);
        builder.append_character(b' ');
        builder.append_string_string(name_string);
        builder.finish(ShouldThrow::ThrowOnError)
    }
}

impl Relocatable {
    pub unsafe fn post_garbage_collection_processing(isolate: Ptr<Isolate>) {
        let mut current = isolate.relocatable_top();
        while !current.is_null() {
            current.dyn_post_garbage_collection();
            current = current.prev;
        }
    }

    /// Reserve space for statics needing saving and restoring.
    pub unsafe fn archive_space_per_thread() -> i32 { size_of::<Ptr<Self>>() as i32 }

    /// Archive statics that are thread-local.
    pub unsafe fn archive_state(isolate: Ptr<Isolate>, to: Ptr<i8>) -> Ptr<i8> {
        *to.cast::<Ptr<Self>>().m() = isolate.relocatable_top();
        isolate.set_relocatable_top(Ptr::null());
        to.offset(Self::archive_space_per_thread() as isize)
    }

    /// Restore statics that are thread-local.
    pub unsafe fn restore_state(isolate: Ptr<Isolate>, from: Ptr<i8>) -> Ptr<i8> {
        isolate.set_relocatable_top(*from.cast::<Ptr<Self>>());
        from.offset(Self::archive_space_per_thread() as isize)
    }

    pub unsafe fn iterate(v: Ptr<RootVisitor>, thread_storage: Ptr<i8>) -> Ptr<i8> {
        let top = *thread_storage.cast::<Ptr<Self>>();
        Self::iterate_relocatable(v, top);
        thread_storage.offset(Self::archive_space_per_thread() as isize)
    }

    pub unsafe fn iterate_isolate(isolate: Ptr<Isolate>, v: Ptr<RootVisitor>) {
        Self::iterate_relocatable(v, isolate.relocatable_top());
    }

    pub unsafe fn iterate_relocatable(v: Ptr<RootVisitor>, top: Ptr<Self>) {
        let mut current = top;
        while !current.is_null() {
            current.dyn_iterate_instance(v);
            current = current.prev;
        }
    }
}

pub unsafe fn write_chunk_list_to_flat(
    chunk_list_head: Tagged<FixedArray>,
    last_chunk_length: u32,
    separator: Tagged<String>,
    sink: *mut u8,
    sink_length: u32,
) {
    let as_string = |string: usize| rt::bit_cast::<usize, Tagged<String>>(string);
    let mut chunk = rt::bit_cast::<_, usize>(chunk_list_head);
    let cage = chunk & CAGE;
    let sink_end = sink.wrapping_add(sink_length as usize);
    let glue = rt::bit_cast::<_, usize>(separator);
    let glue_length = word(glue, STRING_LENGTH) as usize;
    let is_simple = is_sequential_one_byte(glue) && glue_length <= SHORT;
    let mut glue_word = 0;
    if is_simple {
        for i in 0..glue_length {
            glue_word |= (*(glue.wrapping_add(CHARS - TAG + i) as *const u8) as u64) << (8 * i);
        }
    }

    let mut place = Place { element: 0, sink, needs_separator: false };
    // The element before the first one of this chunk.
    let mut last_of_chunk = 0;
    loop {
        let next = word(chunk, FIRST);
        let is_last = next == crate::static_roots::UndefinedValue;
        let capacity = word(chunk, LENGTH);
        let length = if is_last { last_chunk_length } else { capacity };
        check_7!(length > 0, c"length > 0");
        check_7!(length <= capacity, c"length <= chunk_len");
        let first = chunk.wrapping_add(FIRST + 4 - TAG);
        let end = first.wrapping_add((length as usize).wrapping_sub(1).wrapping_mul(4));
        place.element = first;
        loop {
            if is_simple {
                write_short_strings(&raw mut place, end, sink_end as usize, glue_word, glue_length);
            }
            if place.element == end {
                break;
            }
            // If the element is a positive Smi, it represents the number of separators to write. If it is a negative one, it represents the number of times the last string is repeated.
            let value = *(place.element as *const u32);
            let is_string = value & TAG as u32 != 0;
            let count = if is_string { 0 } else { value as i32 >> 1 };
            let separators = if count > 0 { count as usize } else { place.needs_separator as usize };
            if separators > 0 && glue_length > 0 {
                if glue_length == 1 && is_simple {
                    rt::mem::memset(place.sink.cast(), glue_word as i32, separators);
                    place.sink = place.sink.wrapping_add(separators);
                } else {
                    for _ in 0..separators {
                        String::write_to_flat_raw(separator, place.sink, 0, glue_length as u32);
                        place.sink = place.sink.wrapping_add(glue_length);
                    }
                }
            }
            place.needs_separator = is_string || count < 0;
            if is_string {
                let string = cage.wrapping_add(value as usize);
                let length = word(string, STRING_LENGTH);
                String::write_to_flat_raw(as_string(string), place.sink, 0, length);
                place.sink = place.sink.wrapping_add(length as usize);
            } else if count < 0 {
                // The last string again and again, with separators between them, and always all that is there. The numbers have 32 bits as in C++, so that wrong ones in the sandbox lead to no place outside of it.
                let last = cage.wrapping_add(if place.element == first {
                    last_of_chunk
                } else {
                    *(place.element.wrapping_sub(4) as *const u32)
                } as usize);
                let with_separator = word(last, STRING_LENGTH).wrapping_add(glue_length as u32);
                let copy_end = place
                    .sink
                    .wrapping_add(with_separator.wrapping_mul(count.wrapping_neg() as u32) as usize)
                    .wrapping_sub(glue_length);
                let mut there = with_separator;
                while (place.sink as usize) < (copy_end as usize).wrapping_sub(there as usize) {
                    rt::mem::memcpy(place.sink.cast(), place.sink.wrapping_sub(there as usize).cast(), there as usize);
                    place.sink = place.sink.wrapping_add(there as usize);
                    there = there.wrapping_mul(2);
                }
                let rest = (copy_end as usize).wrapping_sub(place.sink as usize) as u32 as usize;
                if rest > 0 {
                    rt::mem::memcpy(
                        place.sink.cast(),
                        place.sink.wrapping_sub(rest).wrapping_sub(glue_length).cast(),
                        rest,
                    );
                    place.sink = place.sink.wrapping_add(rest);
                }
            }
            dcheck!(place.sink as usize <= sink_end as usize, c"sink <= sink_end");
            place.element = place.element.wrapping_add(4);
        }
        if is_last {
            break;
        }
        last_of_chunk = *(end.wrapping_sub(4) as *const u32);
        chunk = cage.wrapping_add(next as usize);
    }
    // Verify we have written to the end of the sink.
    dcheck!(place.sink == sink_end, c"sink == sink_end");
}

pub unsafe fn write_chunk_list_to_flat_u16(
    chunk_list_head: Tagged<FixedArray>,
    last_chunk_length: u32,
    separator: Tagged<String>,
    mut sink: Ptr<u16>,
    sink_length: u32,
) {
    let no_gc = DisallowGarbageCollection::new();
    let separator_length = separator.length();
    let use_one_byte_separator_fast_path =
        separator_length == 1 && size_of::<u16>() == 1 && StringShape::new(separator).is_sequential_one_byte();
    let mut separator_one_char: u8 = 0;
    if use_one_byte_separator_fast_path {
        check!(StringShape::new(separator).is_sequential_one_byte(), c"StringShape(separator).IsSequentialOneByte()");
        check_eq_3!(separator.length(), 1, c"separator->length() == 1");
        separator_one_char =
            *cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(separator).get_chars(no_gc).add(0);
    }
    let mut num_separators: u32 = 0;
    let mut repeat_last: u32 = 0;
    let mut chunk = chunk_list_head;
    let mut last_element = TaggedObject::from_tagged_impl(Smi::zero().base);
    loop {
        let maybe_next_chunk = chunk.get(0);
        let is_last_chunk = is_undefined_object(maybe_next_chunk);
        let chunk_len = *Ptr::to(&mut chunk.ulength()).value_move();
        let length: u32 = if is_last_chunk { last_chunk_length } else { chunk_len };
        check_gt_2!(length, 0, c"length > 0");
        check_le!(length, chunk_len, c"length <= chunk_len");
        for i in 1..length {
            let element = chunk.get(i);
            let element_is_special = is_smi_object(element);
            // If element is a positive Smi, it represents the number of separators to
            // write. If it is a negative Smi, it represents the number of times the
            // last string is repeated.
            if element_is_special {
                let mut count: i32 = 0;
                check!(Object::to_int32_object(element, count.p()), c"Object::ToInt32(element, &count)");
                if count > 0 {
                    num_separators = count as u32;
                    //  Verify that Smis (number of separators) only occur when necessary:
                    //    1) at the beginning
                    //    2) at the end
                    //    3) when the number of separators > 1
                    //      - It is assumed that consecutive Strings will have one
                    //      separator,
                    //        so there is no need for a Smi.
                    // DCHECK(i == 1 || i == length - 1 || num_separators > 1);
                } else {
                    repeat_last = count.wrapping_neg() as u32;
                    // Repeat is only possible when the previous element is not special.
                    // DCHECK_GE(i, 1);
                    // DCHECK(IsString(last_element));
                    // DCHECK_IMPLIES(i == 1, prev_chunk->get(prev_chunk->ulength().value() - 1) == last_element);
                    // DCHECK_IMPLIES(i > 1, chunk->get(i - 1) == last_element);
                }
            }
            // Write separator(s) if necessary.
            if num_separators > 0 && separator_length > 0 {
                // TODO(pwong): Consider doubling strategy employed by
                // runtime-strings.cc
                //              WriteRepeatToFlat().
                // Fast path for single character, single byte separators.
                if use_one_byte_separator_fast_path {
                    // DCHECK_LE(sink + num_separators, sink_end);
                    rt::memset(sink.cast::<rt::c_void>(), separator_one_char as i32, num_separators as usize);
                    // DCHECK_EQ(separator_length, 1);
                    sink = sink.offset(num_separators as isize);
                } else {
                    for _ in 0..num_separators {
                        // DCHECK_LE(sink + separator_length, sink_end);
                        String::write_to_flat(separator, sink, 0, separator_length);
                        sink = sink.offset(separator_length as isize);
                    }
                }
                num_separators = 0;
            }
            // Repeat the last written string |repeat_last| times (including
            // separators).
            if repeat_last > 0 {
                let string_length = cast::<String, Object, _, Tagged<String>>(last_element).length();
                // The implemented logic requires that string length is > 0. Empty
                // strings are handled by repeating the separator (positive smi in the
                // fixed array) already.
                // DCHECK_GT(string_length, 0);
                let length_with_sep = string_length.wrapping_add(separator_length);
                // Only copy separators between elements, not at the start or beginning.
                let copy_end = sink
                    .offset(length_with_sep.wrapping_mul(repeat_last) as isize)
                    .offset((separator_length as isize).wrapping_neg());
                let mut copy_length = length_with_sep;
                while sink < copy_end.offset((copy_length as isize).wrapping_neg()) {
                    // DCHECK_LE(sink + copy_length, sink_end);
                    rt::memcpy(
                        sink.cast::<rt::c_void>(),
                        sink.offset((copy_length as isize).wrapping_neg()).cast::<rt::c_void>(),
                        (copy_length as usize).wrapping_mul(size_of::<u16>()),
                    );
                    sink = sink.offset(copy_length as isize);
                    copy_length = copy_length.wrapping_mul(2);
                }
                let remaining = rt::ptr_diff(copy_end, sink) as u32;
                if remaining > 0 {
                    // DCHECK_LE(sink + remaining, sink_end);
                    rt::memcpy(
                        sink.cast::<rt::c_void>(),
                        sink.offset((remaining as isize).wrapping_neg())
                            .offset((separator_length as isize).wrapping_neg())
                            .cast::<rt::c_void>(),
                        (remaining as usize).wrapping_mul(size_of::<u16>()),
                    );
                    sink = sink.offset(remaining as isize);
                }
                repeat_last = 0;
                num_separators = 1;
            }
            if !element_is_special {
                // DCHECK(IsString(element));
                let string = cast::<String, Object, _, Tagged<String>>(element);
                let string_length = string.length();
                // DCHECK(string_length == 0 || sink < sink_end);
                // write_to_flat is not inlined even with PGO and ThinLTO, so we handle
                // the common sequential cases here to avoid the call overhead.
                let shape = StringShape::new(string);
                if shape.is_sequential_one_byte() {
                    copy_chars_u8_u16_2(
                        sink.raw(),
                        cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(string).get_chars(no_gc).raw(),
                        string_length as usize,
                    );
                } else if shape.is_sequential_two_byte() {
                    copy_chars_u16_u16(
                        sink.raw(),
                        cast::<SeqTwoByteString, String, _, Tagged<SeqTwoByteString>>(string).get_chars(no_gc).raw(),
                        string_length as usize,
                    );
                } else {
                    String::write_to_flat(string, sink, 0, string_length);
                }
                sink = sink.offset(string_length as isize);
                // Next string element, needs at least one separator preceding it.
                num_separators = 1;
            }
            last_element = element;
        }
        // Move on to the next chunk.
        if is_last_chunk {
            break;
        }
        chunk = cast::<FixedArray, Object, _, Tagged<FixedArray>>(maybe_next_chunk);
    }
    // Verify we have written to the end of the sink.
    // DCHECK_EQ(sink, sink_end);
}

impl JSArray {
    /// Support for Array.prototype.join().
    /// Writes a linked list of chunks of strings and separators to a single
    /// destination string. This helpers assumes the chynk encodes separators in
    /// two ways:
    ///   1) Explicitly with a smi, whos value represents the number of repeated
    ///      separators.
    ///   2) Implicitly between two consecutive strings a single separator.
    /// The 0-th element stores a link to the next chunk (FixedArray or undefined).
    ///
    /// In addition repeated strings are represented by a negative smi, indicating
    /// how many times the previously written string has to be repeated.
    ///
    /// Here are some input/output examples given the separator string is ',':
    ///
    ///   [undefined, 1, 'hello', 2, 'world', 1] => ',hello,,world,'
    ///   [undefined, 'hello', 'world']          => 'hello,world'
    ///   [undefined, 'hello', -2, 'world']      => 'hello,hello,hello,world'
    ///   [[undefined, 'a', 'b'], 'c', 'd']      => 'a,b,c,d'
    ///
    /// To avoid any allocations, this helper assumes the destination string is the
    /// exact length necessary to write the strings and separators from the fixed
    /// array.
    /// Since this is called via ExternalReferences, it uses raw Address values:
    /// - {raw_fixed_array} is a tagged FixedArray pointer.
    /// - {raw_separator} and {raw_dest} are tagged String pointers.
    /// - Returns a tagged String pointer.
    pub unsafe fn array_join_concat_to_sequential_string(
        isolate: Ptr<Isolate>,
        raw_chunk_list_head: usize,
        raw_last_chunk_length: usize,
        raw_separator: usize,
        raw_dest: usize,
    ) -> usize {
        let no_gc = DisallowGarbageCollection::new();
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        let chunk_list_head =
            cast::<FixedArray, Object, _, Tagged<FixedArray>>(TaggedObject::with_usize(raw_chunk_list_head));
        let separator = cast::<String, Object, _, Tagged<String>>(TaggedObject::with_usize(raw_separator));
        let dest = cast::<String, Object, _, Tagged<String>>(TaggedObject::with_usize(raw_dest));
        rt::dcheck!(is_fixed_array_heap_object(chunk_list_head.base));
        rt::dcheck!(StringShape::new(dest).is_sequential_one_byte() || StringShape::new(dest).is_sequential_two_byte());
        let last_chunk_length = raw_last_chunk_length as u32;
        if StringShape::new(dest).is_sequential_one_byte() {
            write_chunk_list_to_flat(
                chunk_list_head,
                last_chunk_length,
                separator,
                cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(dest).get_chars(no_gc).raw(),
                dest.length(),
            );
        } else {
            rt::dcheck!(StringShape::new(dest).is_sequential_two_byte());
            write_chunk_list_to_flat_u16(
                chunk_list_head,
                last_chunk_length,
                separator,
                cast::<SeqTwoByteString, String, _, Tagged<SeqTwoByteString>>(dest).get_chars(no_gc),
                dest.length(),
            );
        }
        dest.base.base.ptr()
    }

    pub unsafe fn initialize(isolate: Ptr<Isolate>, array: DirectHandle<Self>, capacity: u32, length: u32) {
        rt::dcheck!(capacity >= 0);
        isolate.factory().new_js_array_storage_js_array(
            array,
            length,
            capacity,
            ArrayStorageAllocationMode::INITIALIZE_ARRAY_ELEMENTS_WITH_HOLE,
        );
    }

    pub unsafe fn set_length_isolate(isolate: Ptr<Isolate>, array: DirectHandle<Self>, new_length: u32) -> Maybe<bool> {
        if array.set_length_would_normalize(new_length) {
            JSObject::normalize_elements(isolate, DirectHandle::from_direct_handle_js_array(array));
        }
        array.get_elements_accessor().set_length(isolate, array, new_length)
    }
}

impl JSProxy {
    /// ES6 9.5.2
    /// ES6: 9.5.2 [[SetPrototypeOf]] (V)
    pub unsafe fn set_prototype(
        isolate: Ptr<Isolate>,
        proxy: DirectHandle<Self>,
        value: DirectHandle<JSPrototype, Handle<JSPrototype>>,
        from_javascript: bool,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        stack_check!(isolate, nothing::<bool>());
        let trap_name =
            <DirectHandle<Name>>::from_handle_internalized_string(isolate.factory().set_prototype_of_string());
        // 1. Assert: Either Type(V) is Object or Type(V) is Null.
        // DCHECK(is_js_receiver(*value) || is_null(*value));
        // 2. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(proxy.handler().base.base),
            isolate,
        );
        // 3. If handler is null, throw a TypeError exception.
        // 4. Assert: Type(handler) is Object.
        if proxy.is_revoked() {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error_with_args_name_direct_handle(MessageTemplate::ProxyRevoked, trap_name)
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
        // 5. Let target be the value of the [[ProxyTarget]] internal slot.
        let target = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(proxy.target()),
            isolate,
        );
        // 6. Let trap be ? GetMethod(handler, "getPrototypeOf").
        let mut trap = DirectHandle::<Object, Handle<Object>>::new();
        if !Object::get_method(isolate, cast::<JSReceiver, Object, _, _>(handler), trap_name)
            .to_direct_handle_ptr(trap.p())
        {
            rt::dcheck!(isolate.has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        // 7. If trap is undefined, then return target.[[SetPrototypeOf]]().
        if is_undefined_object(trap.deref_object()) {
            return JSReceiver::set_prototype(
                isolate,
                target,
                DirectHandle::from_direct_handle_js_prototype(value),
                from_javascript,
                should_throw,
            );
        }
        // 8. Let booleanTrapResult be ToBoolean(? Call(trap, handler, «target, V»)).
        let mut args: [DirectHandle<Object, Handle<Object>>; 2] = [
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(target),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_prototype(value),
        ];
        let mut trap_result = DirectHandle::<Object, Handle<Object>>::new();
        assign_return_on_exception_5!(
            trap_result.p(),
            Execution::call(isolate, trap, handler, vector_of_2(args.p()).to_vector())
        );
        let bool_trap_result = Object::boolean_value(trap_result.deref_object(), isolate);
        // 9. If booleanTrapResult is false, return false.
        if !bool_trap_result {
            return_failure!(
                isolate,
                should_throw,
                new_type_error_with_args_name_direct_handle(MessageTemplate::ProxyTrapReturnedFalsish, trap_name)
            );
        }
        // 10. Let extensibleTarget be ? IsExtensible(target).
        let is_extensible = JSReceiver::is_extensible(isolate, target);
        if is_extensible.is_nothing() {
            return nothing::<bool>();
        }
        // 11. If extensibleTarget is true, return true.
        if is_extensible.from_just() {
            if bool_trap_result {
                return just(true);
            }
            return_failure!(
                isolate,
                should_throw,
                new_type_error_with_args_name_direct_handle(MessageTemplate::ProxyTrapReturnedFalsish, trap_name)
            );
        }
        // 12. Let targetProto be ? target.[[GetPrototypeOf]]().
        let mut target_proto = DirectHandle::<Object, Handle<Object>>::new();
        if !JSReceiver::get_prototype(isolate, target).to_js_prototype(target_proto.p()) {
            rt::dcheck!(isolate.has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        // 13. If SameValue(V, targetProto) is false, throw a TypeError exception.
        if bool_trap_result
            && !Object::same_value(
                TaggedObject::from_tagged_impl(value.deref_2().base.base),
                target_proto.deref_object(),
            )
        {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error(MessageTemplate::ProxySetPrototypeOfNonExtensible)
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
        // 14. Return true.
        just(true)
    }
}

impl JSArray {
    /// If the JSArray has fast elements, and new_length would result in
    /// normalization, returns true.
    pub unsafe fn set_length_would_normalize(&self, new_length: u32) -> bool {
        if !self.has_fast_elements() {
            return false;
        }
        let capacity = *Ptr::to(&mut self.elements().ulength()).value_move();
        let mut new_capacity: u32 = 0;
        Self::set_length_would_normalize_heap(Isolate::Current().heap_mut(), new_length)
            && should_convert_to_slow_elements_js_object(
                Tagged::from_ptr(self.p().cast()),
                capacity,
                new_length.wrapping_sub(1),
                new_capacity.p(),
            )
    }
}

impl AllocationSite {
    pub unsafe fn should_track_with_to(from: ElementsKind, to: ElementsKind) -> bool {
        if !true {
            return false;
        }
        is_more_general_elements_kind_transition(from, to)
    }
}

impl JSArray {
    pub unsafe fn would_change_read_only_length(array: DirectHandle<Self>, index: u32) -> bool {
        let mut length: u32 = 0;
        check!(
            Object::to_array_length(array.length().base, length.p()),
            c"Object::ToArrayLength(array->length(), &length)"
        );
        if length <= index {
            return Self::has_read_only_length(array);
        }
        false
    }
}

impl Symbol {
    pub unsafe fn private_symbol_to_name(&self) -> Ptr<i8> {
        let roots = get_read_only_roots();
        if eq(self.base.base.base.p(), roots.not_mapped_symbol().base.base.base) {
            // not used
            return c"not_mapped_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.uninitialized_symbol().base.base.base) {
            return c"uninitialized_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.megamorphic_symbol().base.base.base) {
            return c"megamorphic_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.elements_transition_symbol().base.base.base) {
            return c"elements_transition_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.mega_dom_symbol().base.base.base) {
            return c"mega_dom_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.array_buffer_wasm_memory_symbol().base.base.base) {
            return c"array_buffer_wasm_memory_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.call_site_info_symbol().base.base.base) {
            return c"call_site_info_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.class_fields_symbol().base.base.base) {
            return c"class_fields_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.class_positions_symbol().base.base.base) {
            return c"class_positions_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.detached_symbol().base.base.base) {
            return c"detached_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.error_end_pos_symbol().base.base.base) {
            return c"error_end_pos_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.error_message_symbol().base.base.base) {
            return c"error_message_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.error_script_symbol().base.base.base) {
            return c"error_script_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.error_stack_symbol().base.base.base) {
            return c"error_stack_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.error_start_pos_symbol().base.base.base) {
            return c"error_start_pos_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.frozen_symbol().base.base.base) {
            return c"frozen_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.interpreter_trampoline_symbol().base.base.base) {
            return c"interpreter_trampoline_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.native_context_index_symbol().base.base.base) {
            return c"native_context_index_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.nonextensible_symbol().base.base.base) {
            return c"nonextensible_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.promise_debug_message_symbol().base.base.base) {
            return c"promise_debug_message_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.promise_forwarding_handler_symbol().base.base.base) {
            return c"promise_forwarding_handler_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.promise_handled_by_symbol().base.base.base) {
            return c"promise_handled_by_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.promise_awaited_by_symbol().base.base.base) {
            return c"promise_awaited_by_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.regexp_result_regexp_input_symbol().base.base.base) {
            return c"regexp_result_regexp_input_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.regexp_result_regexp_last_index_symbol().base.base.base) {
            return c"regexp_result_regexp_last_index_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.sealed_symbol().base.base.base) {
            return c"sealed_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.template_literal_function_literal_id_symbol().base.base.base) {
            return c"template_literal_function_literal_id_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.template_literal_slot_id_symbol().base.base.base) {
            return c"template_literal_slot_id_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.wasm_cross_instance_call_symbol().base.base.base) {
            return c"wasm_cross_instance_call_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.wasm_exception_tag_symbol().base.base.base) {
            return c"wasm_exception_tag_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.wasm_exception_values_symbol().base.base.base) {
            return c"wasm_exception_values_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.wasm_uncatchable_symbol().base.base.base) {
            return c"wasm_uncatchable_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.wasm_debug_proxy_cache_symbol().base.base.base) {
            return c"wasm_debug_proxy_cache_symbol".p();
        }
        if eq(self.base.base.base.p(), roots.wasm_debug_proxy_names_symbol().base.base.base) {
            return c"wasm_debug_proxy_names_symbol".p();
        }
        c"UNKNOWN".p()
    }
}

impl JSPromise {
    pub unsafe fn status(&self) -> PromiseState {
        let value = self.flags().status();
        rt::dcheck!(matches!(value, PromiseState::Pending | PromiseState::Fulfilled | PromiseState::Rejected));
        value
    }

    pub unsafe fn set_status(&self, status: PromiseState) { self.set_flags(self.flags().with_status(status)); }

    pub unsafe fn status_with_status(status: PromiseState) -> Ptr<i8> {
        match status {
            PromiseState::Fulfilled => c"fulfilled".p(),
            PromiseState::Pending => c"pending".p(),
            PromiseState::Rejected => c"rejected".p(),
        }
    }

    pub unsafe fn fulfill(promise: DirectHandle<Self>, value: DirectHandle<Object, Handle<Object>>) -> Handle<Object> {
        let isolate = Isolate::Current();
        // 1. Assert: The value of promise.[[PromiseState]] is "pending".
        let _cmp = matches!(promise.status(), PromiseState::Pending);
        rt::check!(_cmp, v8_fatal, c"Promise::kPending == promise->status()");
        // 2. Let reactions be promise.[[PromiseFulfillReactions]].
        let reactions = DirectHandle::<Object, Handle<Object>>::with_object_object(promise.reactions(), isolate);
        // 3. Set promise.[[PromiseResult]] to value.
        // 4. Set promise.[[PromiseFulfillReactions]] to undefined.
        // 5. Set promise.[[PromiseRejectReactions]] to undefined.
        promise.set_reactions_or_result(
            TaggedUnion::from_tagged_union_3(cast::<JSAny, Object, _, TaggedUnion<JSAny, TaggedObject>>(
                value.deref_object(),
            )),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 6. Set promise.[[PromiseState]] to "fulfilled".
        promise.set_status(PromiseState::Fulfilled);
        // 7. Return TriggerPromiseReactions(reactions, value).
        Self::trigger_promise_reactions(isolate, reactions, value, PromiseReactionType::Fulfill)
    }
}

pub unsafe fn move_message_to_promise(isolate: Ptr<Isolate>, promise: DirectHandle<JSPromise>) {
    if !isolate.has_pending_message() {
        return;
    }
    if isolate.debug().is_active() {
        let message = DirectHandle::<Object, Handle<Object>>::with_object_object(isolate.pending_message(), isolate);
        let key = <DirectHandle<Symbol>>::from_handle(isolate.factory().promise_debug_message_symbol());
        Object::set_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_promise(promise),
            DirectHandle::from_direct_handle_symbol(key),
            message,
            StoreOrigin::MaybeKeyed,
            just(ShouldThrow::ThrowOnError),
        )
        .assert();
    }
    // The message object for a rejected promise was only stored for this purpose.
    // Clear it, otherwise we might leak memory.
    isolate.clear_pending_message();
}

impl JSPromise {
    /// https://tc39.es/ecma262/#sec-rejectpromise
    pub unsafe fn reject(
        promise: DirectHandle<Self>,
        reason: DirectHandle<Object, Handle<Object>>,
        debug_event: bool,
    ) -> MaybeHandle<Object> {
        let isolate = Isolate::Current();
        rt::dcheck!(!isolate.cast::<v8_isolate::Isolate>().get_current_context().base.base.is_empty());
        move_message_to_promise(isolate, promise);
        if debug_event {
            isolate.debug().on_promise_reject(DirectHandle::from_direct_handle_js_promise(promise), reason);
            if isolate.check_termination_after_callback() {
                return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
            }
        }
        isolate.run_all_promise_hooks(
            PromiseHookType::Resolve,
            promise,
            DirectHandle::from_handle_undefined(isolate.factory().undefined_value()),
        );
        if isolate.check_termination_after_callback() {
            return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
        }
        // 1. Assert: The value of promise.[[PromiseState]] is "pending".
        let _cmp = matches!(promise.status(), PromiseState::Pending);
        rt::check!(_cmp, v8_fatal, c"Promise::kPending == promise->status()");
        // 2. Let reactions be promise.[[PromiseRejectReactions]].
        let reactions = DirectHandle::<Object, Handle<Object>>::with_object_object(promise.reactions(), isolate);
        // 3. Set promise.[[PromiseResult]] to reason.
        // 4. Set promise.[[PromiseFulfillReactions]] to undefined.
        // 5. Set promise.[[PromiseRejectReactions]] to undefined.
        promise.set_reactions_or_result(
            TaggedUnion::from_tagged_union_3(cast::<JSAny, Object, _, TaggedUnion<JSAny, TaggedObject>>(
                reason.deref_object(),
            )),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 6. Set promise.[[PromiseState]] to "rejected".
        promise.set_status(PromiseState::Rejected);
        // 7. If promise.[[PromiseIsHandled]] is false, perform
        //    HostPromiseRejectionTracker(promise, "reject").
        if !promise.has_handler() {
            isolate.report_promise_reject(promise, reason, PromiseRejectEvent::PromiseRejectWithNoHandler);
            if isolate.check_termination_after_callback() {
                return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
            }
        }
        // 8. Return TriggerPromiseReactions(reactions, reason).
        MaybeHandle::from_handle_2(Self::trigger_promise_reactions(
            isolate,
            reactions,
            reason,
            PromiseReactionType::Reject,
        ))
    }

    /// https://tc39.es/ecma262/#sec-promise-resolve-functions
    pub unsafe fn resolve(
        promise: DirectHandle<Self>,
        resolution_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeHandle<Object> {
        let isolate = Isolate::Current();
        rt::dcheck!(!isolate.cast::<v8_isolate::Isolate>().get_current_context().base.base.is_empty());
        isolate.run_promise_hook(
            PromiseHookType::Resolve,
            promise,
            DirectHandle::from_handle_undefined(isolate.factory().undefined_value()),
        );
        if isolate.check_termination_after_callback() {
            return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
        }
        // 7. If SameValue(resolution, promise) is true, then
        if promise.is_identical_to_direct_handle_2(resolution_obj) {
            // a. Let selfResolutionError be a newly created TypeError object.
            let self_resolution_error = DirectHandle::<Object, Handle<Object>>::from_handle_js_object(
                isolate
                    .factory()
                    .new_type_error_with_args_object_direct_handle(MessageTemplate::PromiseCyclic, resolution_obj),
            );
            // b. Return RejectPromise(promise, selfResolutionError).
            return Self::reject(promise, self_resolution_error, true);
        }
        // 8. If Type(resolution) is not Object, then
        let mut resolution_recv = <DirectHandle<JSReceiver>>::new();
        if !try_cast_direct_handle::<
            _,
            _,
            _,
            _,
            TaggedObject,
            CastTraitsImpl<JSReceiver>,
            CastTraitsJSReceiver,
            CastTraitsJSReceiver,
            (),
            _,
            _,
        >(resolution_obj, resolution_recv.p())
        {
            // a. Return FulfillPromise(promise, resolution).
            return MaybeHandle::from_handle_2(Self::fulfill(promise, resolution_obj));
        }
        // 9. Let then be Get(resolution, "then").
        // Make sure a lookup of "then" on any JSPromise whose [[Prototype]] is the
        // initial %PromisePrototype% yields the initial method. In addition this
        // protector also guards the negative lookup of "then" on the intrinsic
        // %ObjectPrototype%, meaning that such lookups are guaranteed to yield
        // undefined without triggering any side-effects.
        let then: MaybeDirectHandle<Object> = if is_js_promise_heap_object(resolution_recv.deref().base)
            && resolution_recv.map().prototype().base.map().instance_type() == instance_types::JS_PROMISE_PROTOTYPE_TYPE
            && Protectors::is_promise_then_lookup_chain_intact(isolate)
        {
            // We can skip the "then" lookup on {resolution} if its [[Prototype]]
            // is the (initial) Promise.prototype and the Promise#then protector
            // is intact, as that guards the lookup path for the "then" property
            // on JSPromise instances which have the (initial) %PromisePrototype%.
            let resolution_proto_context =
                cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(resolution_recv.map().prototype())
                    .get_creation_context_with_isolate(isolate)
                    .to_handle_checked();
            MaybeDirectHandle::from_direct_handle_2(DirectHandle::<Object, Handle<Object>>::with_object_object(
                TaggedObject::from_tagged_impl(resolution_proto_context.promise_then().base.base),
                isolate,
            ))
        } else {
            MaybeDirectHandle::from_maybe_handle(JSReceiver::get_property(
                isolate,
                resolution_recv,
                DirectHandle::from_handle_internalized_string(isolate.factory().then_string()),
            ))
        };
        // 10. If then is an abrupt completion, then
        let mut then_action = DirectHandle::<Object, Handle<Object>>::new();
        if !then.to_handle_direct_handle_ptr(then_action.p()) {
            // The "then" lookup can cause termination.
            if !isolate.is_catchable_by_javascript(isolate.exception()) {
                return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
            }
            // a. Return RejectPromise(promise, then.[[Value]]).
            let reason = DirectHandle::<Object, Handle<Object>>::with_object_object(isolate.exception(), isolate);
            isolate.clear_exception();
            return Self::reject(promise, reason, false);
        }
        // 11. Let thenAction be then.[[Value]].
        // 12. If IsCallable(thenAction) is false, then
        if !is_callable(then_action.deref_object()) {
            // a. Return FulfillPromise(promise, resolution).
            return MaybeHandle::from_handle_2(Self::fulfill(
                promise,
                DirectHandle::from_direct_handle_js_receiver(resolution_recv),
            ));
        }
        // 13. Let job be NewPromiseResolveThenableJob(promise, resolution,
        //                                             thenAction).
        let mut then_context = <DirectHandle<NativeContext>>::new();
        if !JSReceiver::get_context_for_microtask(cast::<JSReceiver, Object, _, _>(then_action))
            .to_handle_direct_handle(then_context.p())
        {
            then_context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
        }
        let task = isolate.factory().new_promise_resolve_thenable_job_task(
            promise,
            resolution_recv,
            cast::<JSReceiver, Object, _, _>(then_action),
            DirectHandle::from_direct_handle_native_context(then_context),
        );
        if isolate.debug().is_active() && is_js_promise_heap_object(resolution_recv.deref().base) {
            // Mark the dependency of the new {promise} on the {resolution}.
            Object::set_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(resolution_recv),
                DirectHandle::from_handle_symbol(isolate.factory().promise_handled_by_symbol()),
                DirectHandle::from_direct_handle_js_promise(promise),
                StoreOrigin::MaybeKeyed,
                nothing::<ShouldThrow>(),
            )
            .check();
        }
        let microtask_queue = then_context.microtask_queue();
        if !microtask_queue.is_null() {
            microtask_queue.enqueue_microtask(Tagged::from_tagged(task.deref()));
        }
        // 15. Return undefined.
        MaybeHandle::from_handle(isolate.factory().undefined_value())
    }

    /// https://tc39.es/ecma262/#sec-triggerpromisereactions
    pub unsafe fn trigger_promise_reactions(
        isolate: Ptr<Isolate>,
        mut reactions: DirectHandle<Object, Handle<Object>>,
        argument: DirectHandle<Object, Handle<Object>>,
        type_: PromiseReactionType,
    ) -> Handle<Object> {
        check!(
            HeapObject::is_smi_object(reactions.deref_object()) || is_promise_reaction(reactions.deref_object()),
            c"IsSmi(*reactions) || IsPromiseReaction(*reactions)"
        );
        // We need to reverse the {reactions} here, since we record them
        // on the JSPromise in the reverse order.
        let mut current =
            cast::<Union<Smi, PromiseReaction>, Object, _, TaggedUnion<Union<Smi, PromiseReaction>, TaggedObject>>(
                reactions.deref_object(),
            );
        let mut reversed = TaggedUnion::<Union<Smi, PromiseReaction>, TaggedObject>::from_tagged_smi(Smi::zero());
        while !HeapObject::is_smi(current) {
            let next = cast::<PromiseReaction, Union<Smi, PromiseReaction>, _, Tagged<PromiseReaction>>(current).next();
            cast::<PromiseReaction, Union<Smi, PromiseReaction>, _, Tagged<PromiseReaction>>(current)
                .set_next(reversed, WriteBarrierMode::UPDATE_WRITE_BARRIER);
            reversed = current;
            current = next;
        }
        reactions = DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi_union_4(direct_handle_tagged(
            reversed, isolate,
        ));
        // Morph the {reactions} into PromiseReactionJobTasks
        // and push them onto the microtask queue.
        while !HeapObject::is_smi_object(reactions.deref_object()) {
            let task = cast::<HeapObject, Object, _, DirectHandle<HeapObject>>(reactions);
            let reaction = cast::<PromiseReaction, HeapObject, _, DirectHandle<PromiseReaction>>(task);
            reactions = DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi_union_4(direct_handle_tagged(
                reaction.next(),
                isolate,
            ));
            // According to HTML, we use the context of the appropriate handler as the
            // context of the microtask. See step 3 of HTML's enqueue_job:
            // https://html.spec.whatwg.org/C/#enqueuejob(queuename,-job,-arguments)
            let mut handler_context = <DirectHandle<NativeContext>>::new();
            let primary_handler: DirectHandle<UnionJSFunction, Handle<UnionJSFunction>>;
            let secondary_handler: DirectHandle<UnionJSFunction, Handle<UnionJSFunction>>;
            if matches!(type_, PromiseReactionType::Fulfill) {
                primary_handler = DirectHandle::<UnionJSFunction, Handle<UnionJSFunction>>::from_direct_handle_js_bound_function_union(direct_handle_tagged(reaction.fulfill_handler(), isolate));
                secondary_handler = DirectHandle::<UnionJSFunction, Handle<UnionJSFunction>>::from_direct_handle_js_bound_function_union(direct_handle_tagged(reaction.reject_handler(), isolate));
            } else {
                primary_handler = DirectHandle::<UnionJSFunction, Handle<UnionJSFunction>>::from_direct_handle_js_bound_function_union(direct_handle_tagged(reaction.reject_handler(), isolate));
                secondary_handler = DirectHandle::<UnionJSFunction, Handle<UnionJSFunction>>::from_direct_handle_js_bound_function_union(direct_handle_tagged(reaction.fulfill_handler(), isolate));
            }
            let mut has_handler_context = false;
            if is_js_receiver_heap_object(primary_handler.deref_2().base) {
                if is_js_generator_object_heap_object(primary_handler.deref_2().base) {
                    let context = cast::<JSGeneratorObject, UnionJSFunction, _, Tagged<JSGeneratorObject>>(
                        primary_handler.deref_2(),
                    )
                    .context();
                    handler_context = direct_handle_tagged::<NativeContext, _, Handle_2<NativeContext>>(
                        context.native_context(),
                        isolate,
                    );
                    has_handler_context = true;
                } else {
                    has_handler_context =
                        JSReceiver::get_context_for_microtask(cast::<JSReceiver, UnionJSFunction, _, _>(
                            primary_handler,
                        ))
                        .to_handle_direct_handle(handler_context.p());
                }
            }
            if !has_handler_context && is_js_receiver_heap_object(secondary_handler.deref_2().base) {
                if is_js_generator_object_heap_object(secondary_handler.deref_2().base) {
                    let context = cast::<JSGeneratorObject, UnionJSFunction, _, Tagged<JSGeneratorObject>>(
                        secondary_handler.deref_2(),
                    )
                    .context();
                    handler_context = direct_handle_tagged::<NativeContext, _, Handle_2<NativeContext>>(
                        context.native_context(),
                        isolate,
                    );
                    has_handler_context = true;
                } else {
                    has_handler_context =
                        JSReceiver::get_context_for_microtask(cast::<JSReceiver, UnionJSFunction, _, _>(
                            secondary_handler,
                        ))
                        .to_handle_direct_handle(handler_context.p());
                }
            }
            if !has_handler_context {
                handler_context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
            }
            const { assert!(size_of::<PromiseReaction>() as i32 == size_of::<PromiseReactionJobTask>() as i32) };
            if matches!(type_, PromiseReactionType::Fulfill) {
                task.set_map_isolate(
                    isolate,
                    Tagged::from_tagged_read_only(
                        ReadOnlyRoots::from_isolate(isolate).promise_fulfill_reaction_job_task_map(),
                    ),
                    RELEASE_STORE,
                );
                cast::<PromiseFulfillReactionJobTask, HeapObject, _, DirectHandle<PromiseFulfillReactionJobTask>>(task)
                    .set_argument(argument.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                cast::<PromiseFulfillReactionJobTask, HeapObject, _, DirectHandle<PromiseFulfillReactionJobTask>>(task)
                    .set_context(Tagged::from_tagged(handler_context.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                const {
                    assert!(
                        offset_of!(PromiseReaction, fulfill_handler) as i32
                            == offset_of!(PromiseFulfillReactionJobTask, base.handler) as i32
                    )
                };
                const {
                    assert!(
                        offset_of!(PromiseReaction, promise_or_capability) as i32
                            == offset_of!(PromiseFulfillReactionJobTask, base.promise_or_capability) as i32
                    )
                };
                const {
                    assert!(
                        offset_of!(PromiseReaction, continuation_preserved_embedder_data) as i32
                            == offset_of!(PromiseFulfillReactionJobTask, base.base.continuation_preserved_embedder_data)
                                as i32
                    )
                };
            } else {
                task.set_map_isolate(
                    isolate,
                    Tagged::from_tagged_read_only(
                        ReadOnlyRoots::from_isolate(isolate).promise_reject_reaction_job_task_map(),
                    ),
                    RELEASE_STORE,
                );
                cast::<PromiseRejectReactionJobTask, HeapObject, _, DirectHandle<PromiseRejectReactionJobTask>>(task)
                    .set_argument(argument.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                cast::<PromiseRejectReactionJobTask, HeapObject, _, DirectHandle<PromiseRejectReactionJobTask>>(task)
                    .set_context(Tagged::from_tagged(handler_context.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                cast::<PromiseRejectReactionJobTask, HeapObject, _, DirectHandle<PromiseRejectReactionJobTask>>(task)
                    .set_handler(primary_handler.deref_2(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                const {
                    assert!(
                        offset_of!(PromiseReaction, promise_or_capability) as i32
                            == offset_of!(PromiseRejectReactionJobTask, base.promise_or_capability) as i32
                    )
                };
                const {
                    assert!(
                        offset_of!(PromiseReaction, continuation_preserved_embedder_data) as i32
                            == offset_of!(PromiseRejectReactionJobTask, base.base.continuation_preserved_embedder_data)
                                as i32
                    )
                };
            }
            let microtask_queue = handler_context.microtask_queue();
            if !microtask_queue.is_null() {
                microtask_queue.enqueue_microtask(Tagged::from_tagged(
                    cast::<PromiseReactionJobTask, HeapObject, _, DirectHandle<PromiseReactionJobTask>>(task).deref(),
                ));
            }
        }
        Handle::from_handle(isolate.factory().undefined_value())
    }

    pub unsafe fn perform_promise_all(
        isolate: Ptr<Isolate>,
        promises: Ptr<DirectHandleVector<Self>>,
    ) -> MaybeHandle<Self> {
        let factory = isolate.factory();
        let capability_promise = factory.new_js_promise(DirectHandle::new());
        let promise_resolving_functions_context =
            factory.create_promise_resolving_functions_context(DirectHandle::from_handle(capability_promise));
        let capability_resolve: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    DirectHandle::from_handle(factory.promise_capability_default_resolve_shared_fun()),
                    promise_resolving_functions_context
                )
            );
            <DirectHandle<JSFunction>>::from_handle(t.build())
        };
        let capability_reject: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    DirectHandle::from_handle(factory.promise_capability_default_reject_shared_fun()),
                    promise_resolving_functions_context
                )
            );
            <DirectHandle<JSFunction>>::from_handle(t.build())
        };
        let capability = factory.create_promise_capability_object(
            DirectHandle::from_handle(capability_promise),
            capability_resolve,
            capability_reject,
        );
        let resolve_element_context = factory.create_promise_all_resolve_element_context(capability);
        // For catch prediction, don't treat the .then calls as handling it;
        // instead, recurse outwards.
        if isolate.debug().is_active() {
            Object::set_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_function(capability_reject),
                DirectHandle::from_handle_symbol(factory.promise_forwarding_handler_symbol()),
                DirectHandle::from_handle_true(factory.true_value()),
                StoreOrigin::MaybeKeyed,
                just(ShouldThrow::ThrowOnError),
            )
            .check();
        }
        let length = promises.size() as i32;
        if length == 0 {
            let empty_array = <DirectHandle<JSArray>>::from_handle(factory.new_js_array_with_elements(
                DirectHandle::from_handle_fixed_array(factory.empty_fixed_array()),
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
            let mut resolve_args: [DirectHandle<Object, Handle<Object>>; 1] =
                [DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_array(empty_array)];
            return_on_exception_2!(Execution::call(
                isolate,
                DirectHandle::from_direct_handle_js_function(capability_resolve),
                DirectHandle::from_handle_undefined(factory.undefined_value()),
                vector_of_2(resolve_args.p()).to_vector()
            ));
            return MaybeHandle::from_handle(capability_promise);
        }
        if length >= <BitField<i32, 10, 20>>::MAX as i32 {
            let mut error = DirectHandle::<Object, Handle<Object>>::from_handle_js_object(
                factory.new_range_error_with_args_string_handle(
                    MessageTemplate::TooManyElementsInPromiseCombinator,
                    factory.new_string_from_ascii_checked(c"all".p(), AllocationType::Young),
                ),
            );
            return_on_exception_2!(Execution::call(
                isolate,
                DirectHandle::from_direct_handle_js_function(capability_reject),
                DirectHandle::from_handle_undefined(factory.undefined_value()),
                vector_of_with_size(error.p(), 1).to_vector()
            ));
            return MaybeHandle::from_handle(capability_promise);
        }
        let values = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
            length as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        for i in 0..length {
            values.set_value(
                i as u32,
                TaggedObject::from_tagged_impl(factory.promise_hole_value().deref().base.base),
                DEFAULT_MODE,
            );
        }
        resolve_element_context.set_no_cell(
            PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_VALUES_SLOT as i32,
            TaggedObject::from_tagged_impl(values.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        resolve_element_context.set_no_cell(
            PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_REMAINING_SLOT as i32,
            TaggedObject::from_tagged_impl(Smi::from_int(length).base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        for i in 0..length {
            let promise = promises.index(i as usize);
            let resolve_element = factory.create_promise_all_resolve_element_function(resolve_element_context, i + 1);
            let mut args: [DirectHandle<Object, Handle<Object>>; 3] = [
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_function(resolve_element),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_function(capability_reject),
                DirectHandle::<Object, Handle<Object>>::from_handle_undefined(factory.undefined_value()),
            ];
            return_on_exception_2!(Execution::call_builtin(
                isolate,
                DirectHandle::from_handle(isolate.perform_promise_then()),
                DirectHandle::from_direct_handle_js_promise(*promise),
                vector_of_2(args.p()).to_vector()
            ));
            // For catch prediction, mark that rejections here are
            // semantically handled by the combined Promise.
            if isolate.debug().is_active() {
                Object::set_property_isolate(
                    isolate,
                    DirectHandle::from_direct_handle_js_promise(*promise),
                    DirectHandle::from_handle_symbol(factory.promise_handled_by_symbol()),
                    DirectHandle::<Object, Handle<Object>>::from_handle_js_promise(capability_promise),
                    StoreOrigin::MaybeKeyed,
                    nothing::<ShouldThrow>(),
                )
                .check();
            }
        }
        MaybeHandle::from_handle(capability_promise)
    }
}

pub static HASH_BITS: rt::Const<u32> = rt::Const::new(BIT_FIELD_SIZE_20 as u32);

impl<Derived: Copy, ShapeT: Copy> HashTable<Derived, ShapeT> {
    /// Garbage collection support.
    pub unsafe fn iterate_prefix<const N: i32>(&self, v: Ptr<ObjectVisitor>) {
        BodyDescriptorBase::iterate_pointers_object_visitor(
            TaggedHeapObject::from_heap_object(self.base.base.base.base.base.p()),
            0,
            N,
            v,
        );
    }

    pub unsafe fn iterate_elements<const N: i32>(&self, v: Ptr<ObjectVisitor>) {
        BodyDescriptorBase::iterate_pointers_object_visitor(
            TaggedHeapObject::from_heap_object(self.base.base.base.base.base.p()),
            N,
            <TaggedArrayBase<FixedArray, Object>>::size_for(*Ptr::to(&mut self.ulength()).value_move() as i32),
            v,
        );
    }

    /// Returns a new HashTable object or reports a fatal OOM error if maximum
    /// table capacity is exceeded.
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle_2<Derived>
    where
        Self: NewInternal<Isolate, Derived>,
    {
        let mut result = Handle_2::<Derived>::new();
        if Self::try_new::<Isolate, { MAX_CAPACITY }>(isolate, at_least_space_for, allocation, capacity_option)
            .to(result.p())
        {
            return result;
        }
        isolate.fatal_process_out_of_heap_memory(c"invalid table size".p());
        unreachable!()
    }

    pub unsafe fn make_local_isolate<const N: u32>(
        isolate: Ptr<LocalIsolate>,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle_2<Derived>
    where
        Self: NewInternal<LocalIsolate, Derived>,
    {
        let mut result = Handle_2::<Derived>::new();
        if Self::try_new::<LocalIsolate, N>(isolate, at_least_space_for, allocation, capacity_option).to(result.p()) {
            return result;
        }
        isolate.fatal_process_out_of_heap_memory(c"invalid table size".p())
    }

    pub unsafe fn make_isolate(
        isolate: Ptr<Isolate>,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle_2<Derived>
    where
        Self: NewInternal<Isolate, Derived>,
    {
        let mut result = Handle_2::<Derived>::new();
        if Self::try_new::<Isolate, { MAX_CAPACITY_2 }>(isolate, at_least_space_for, allocation, capacity_option)
            .to(result.p())
        {
            return result;
        }
        isolate.fatal_process_out_of_heap_memory(c"invalid table size".p());
        unreachable!()
    }

    /// Returns a new HashTable object or an empty handle if maximum table
    /// capacity is exceeded (no exception is thrown in this case).
    pub unsafe fn try_new<IsolateT: Copy, const N: u32>(
        isolate: Ptr<IsolateT>,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> MaybeHandle<Derived>
    where
        Self: NewInternal<IsolateT, Derived>,
    {
        // DCHECK_LE(0, at_least_space_for);
        let capacity: u32;
        if matches!(capacity_option, MinimumCapacity::USE_CUSTOM_MINIMUM_CAPACITY) {
            // DCHECK(base::bits::is_power_of_two(at_least_space_for));
            capacity = at_least_space_for;
            if capacity > N {
                return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
            }
        } else {
            // Max |at_least_space_for| value that's about to make the table capacity
            // exceed the HashTable::MAX_CAPACITY_2.
            let max_at_least_space_for = N * 2 / 3;
            if at_least_space_for > max_at_least_space_for {
                return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
            }
            capacity = HashTableBase::compute_capacity(at_least_space_for);
            // DCHECK_LE(capacity, HashTable::MAX_CAPACITY_2);
        }
        MaybeHandle::from_handle(<Self as NewInternal<IsolateT, Derived>>::new_internal(isolate, capacity, allocation))
    }

    pub unsafe fn new_internal<const N: i32, const M: i32, T: Copy>(
        isolate: Ptr<Isolate>,
        capacity: u32,
        allocation: AllocationType,
    ) -> Handle_2<Derived>
    where
        T: GetMap,
    {
        let factory = isolate.factory();
        let length = Self::entry_to_index::<N, M>(InternalIndex::new(capacity as usize));
        // DCHECK_GE(length, 0);
        let array = factory.new_fixed_array_with_map::<Isolate>(
            <T as GetMap>::get_map(isolate.roots_table()),
            length as u32,
            allocation,
        );
        let table = cast::<Derived, FixedArray, _, Handle_2<Derived>>(array);
        let raw_table = table.deref();
        raw_table.arrow().cast::<HashTableBase>().set_number_of_elements(0);
        raw_table.arrow().cast::<HashTableBase>().set_number_of_deleted_elements(0);
        raw_table.arrow().cast::<Self>().set_capacity(capacity);
        table
    }

    pub unsafe fn new_internal_local_isolate<const N: i32, const M: i32, T: Copy>(
        isolate: Ptr<LocalIsolate>,
        capacity: u32,
        allocation: AllocationType,
    ) -> Handle_2<Derived>
    where
        T: GetMap,
    {
        let factory = isolate.factory();
        let length = Self::entry_to_index::<N, M>(InternalIndex::new(capacity as usize));
        // DCHECK_GE(length, 0);
        let array = factory.new_fixed_array_with_map::<LocalIsolate>(
            <T as GetMap>::get_map(isolate.roots_table()),
            length as u32,
            allocation,
        );
        let table = cast::<Derived, FixedArray, _, Handle_2<Derived>>(array);
        let raw_table = table.deref();
        raw_table.arrow().cast::<HashTableBase>().set_number_of_elements(0);
        raw_table.arrow().cast::<HashTableBase>().set_number_of_deleted_elements(0);
        raw_table.arrow().cast::<Self>().set_capacity(capacity);
        table
    }

    /// Rehashes this hash-table into the new table.
    pub unsafe fn rehash_with_new_table<const N: i32, const M: i32, T: Copy, const K: i32>(
        &self,
        new_table: Tagged<Derived>,
    ) where
        T: HashForObject,
        Self: FirstProbe,
    {
        let no_gc = DisallowGarbageCollection::new();
        rt::object!(WriteBarrierModeScope, mut mode = new_table.arrow().cast::<HeapObject>().get_write_barrier_mode(no_gc));
        // DCHECK_LT(NumberOfElements(), new_table->capacity());
        // Copy prefix to new array.
        for i in HashTableBase::PREFIX_START_INDEX..N {
            new_table.arrow().cast::<TaggedArrayBase<FixedArray, Object>>().set_value(
                i as u32,
                self.get(i as u32),
                mode.deref(),
            );
        }
        // Rehash the elements.
        let roots = get_read_only_roots();
        let range = self.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let from_index = Self::entry_to_index::<M, N>(i) as u32;
                let k = self.get(from_index);
                if !Self::is_key(roots, k) {
                    break 'next;
                }
                let hash = <T as HashForObject>::hash_for_object(roots, k);
                let insertion_index = Self::entry_to_index::<M, N>(
                    new_table.arrow().cast::<Self>().find_insertion_entry_read_only_roots::<M, N>(roots, hash),
                ) as u32;
                new_table.arrow().cast::<Self>().set_key_with_mode(
                    insertion_index as i32,
                    self.get(from_index),
                    mode.deref(),
                );
                for j in 1..K {
                    new_table.arrow().cast::<TaggedArrayBase<FixedArray, Object>>().set_value(
                        insertion_index.wrapping_add(j as u32),
                        self.get(from_index.wrapping_add(j as u32)),
                        mode.deref(),
                    );
                }
            }
            begin.inc();
        }
        new_table.arrow().cast::<HashTableBase>().set_number_of_elements(self.number_of_elements() as i32);
        new_table.arrow().cast::<HashTableBase>().set_number_of_deleted_elements(0);
    }

    /// Returns _expected_ if one of entries given by the first _probe_ probes is
    /// equal to  _expected_. Otherwise, returns the entry given by the probe
    /// number _probe_.
    pub unsafe fn entry_for_probe<T: Copy>(
        &self,
        roots: ReadOnlyRoots,
        k: TaggedObject,
        probe: i32,
        expected: InternalIndex,
    ) -> InternalIndex
    where
        T: HashForObject,
        Self: FirstProbe,
    {
        let hash = <T as HashForObject>::hash_for_object(roots, k);
        let capacity = self.capacity();
        let mut entry = <Self as FirstProbe>::first_probe(hash, capacity);
        for i in 1..probe {
            if entry.eq(expected) {
                return expected;
            }
            entry = HashTableBase::next_probe(entry, i as u32, capacity);
        }
        entry
    }

    pub unsafe fn swap<const N: i32, const M: i32, const K: usize, const L: i32>(
        &self,
        entry1: InternalIndex,
        entry2: InternalIndex,
        mode: WriteBarrierMode,
    ) {
        let index1 = Self::entry_to_index::<N, M>(entry1);
        let index2 = Self::entry_to_index::<N, M>(entry2);
        let mut temp = rt::room::<[TaggedObject; K]>();
        rt::construct_array(temp.p().cast::<TaggedObject>(), rt::len(temp.p()), |e_1| *e_1.m() = TaggedObject::new());
        let self_ = self.p().cast::<Derived>();
        for j in 0..L {
            *temp.p().cast::<TaggedObject>().offset(j as isize).m() = self.get(index1.wrapping_add(j) as u32);
        }
        self_.cast::<Self>().set_key_with_mode(index1, self.get(index2 as u32), mode);
        for j in 1..L {
            self.set_value(index1.wrapping_add(j) as u32, self.get(index2.wrapping_add(j) as u32), mode);
        }
        self_.cast::<Self>().set_key_with_mode(index2, temp[0], mode);
        for j in 1..L {
            self.set_value(index2.wrapping_add(j) as u32, *temp.p().cast::<TaggedObject>().offset(j as isize), mode);
        }
    }

    /// Rehashes the table in-place.
    pub unsafe fn rehash<const N: i32, const M: i32, T: Copy, const K: usize, const L: i32>(&self)
    where
        T: HashForObject,
        Self: FirstProbe,
    {
        let no_gc = DisallowGarbageCollection::new();
        rt::object!(WriteBarrierModeScope, mut mode = self.get_write_barrier_mode(no_gc));
        let roots = ReadOnlyHeap::early_get_read_only_roots(TaggedHeapObject::from_heap_object(
            self.base.base.base.base.base.p(),
        ));
        let capacity = self.capacity();
        let mut done = false;
        let mut probe: i32 = 1;
        while !done {
            // All elements at entries given by one of the first _probe_ probes
            // are placed correctly. Other elements might need to be moved.
            done = true;
            // {current} is advanced manually below, when appropriate.
            let current = InternalIndex::new(0);
            while current.raw_value() < capacity as usize {
                let current_key = self.key_at::<N, M>(current);
                if !Self::is_key_early_read_only_roots(roots, current_key) {
                    current.inc(); // Advance to next entry.
                    continue;
                }
                let target = self.entry_for_probe::<T>(roots.base, current_key, probe, current);
                if current.eq(target) {
                    current.inc(); // Advance to next entry.
                    continue;
                }
                let target_key = self.key_at::<N, M>(target);
                if !Self::is_key_early_read_only_roots(roots, target_key)
                    || self.entry_for_probe::<T>(roots.base, target_key, probe, target).ne(target)
                {
                    // Put the current element into the correct position.
                    self.swap::<N, M, K, L>(current, target, mode.deref());
                    // The other element will be processed on the next iteration,
                    // so don't advance {current} here!
                } else {
                    // The place for the current element is occupied. Leave the element
                    // for the next probe.
                    done = false;
                    current.inc(); // Advance to next entry.
                }
            }
            probe = probe.wrapping_add(1);
        }
        // Wipe deleted entries.
        let the_hole = Tagged::from_tagged_read_only(roots.the_hole_value());
        let undefined = roots.undefined_value().base.base;
        let self_ = self.p().cast::<Derived>();
        let range = InternalIndexRange::new(capacity as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let current = begin.deref();
            if self.key_at::<N, M>(current).eq(the_hole.base.base) {
                self_.cast::<Self>().set_key_with_mode(
                    Self::entry_to_index::<N, M>(current) + ENTRY_KEY_INDEX,
                    TaggedObject::from_tagged_impl(undefined.base),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
            }
            begin.inc();
        }
        self.set_number_of_deleted_elements(0);
    }

    /// Ensure enough space for n additional elements.
    pub unsafe fn ensure_capacity_direct_handle<IsolateT: Copy, const N: u32>(
        isolate: Ptr<IsolateT>,
        table: DirectHandle<Derived>,
        n: i32,
        allocation: AllocationType,
    ) -> DirectHandle<Derived>
    where
        Self: Make<IsolateT, Derived, N> + Rehash<Derived>,
    {
        if table.arrow().arrow().arrow().cast::<Self>().has_sufficient_capacity_to_add(n) {
            return table;
        }
        let capacity = table.arrow().arrow().arrow().cast::<HashTableBase>().capacity() as i32;
        let new_nof =
            (table.arrow().arrow().arrow().cast::<HashTableBase>().number_of_elements() as i32).wrapping_add(n);
        let use_old_space = matches!(allocation, AllocationType::Old)
            || (capacity > MIN_CAPACITY_FOR_OLD_GROWTH
                && !HeapLayout::in_young_generation_heap_object(table.deref().base));
        let new_table = <DirectHandle<Derived>>::from_handle(<Self as Make<IsolateT, Derived, N>>::make(
            isolate,
            new_nof as u32,
            if use_old_space { AllocationType::Old } else { AllocationType::Young },
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        ));
        <Self as Rehash<Derived>>::rehash(&table.arrow().arrow().arrow().cast::<Self>(), new_table.deref());
        new_table
    }

    pub unsafe fn ensure_capacity<IsolateT: Copy, const N: u32>(
        isolate: Ptr<IsolateT>,
        table: Handle_2<Derived>,
        n: i32,
        allocation: AllocationType,
    ) -> Handle_2<Derived>
    where
        Self: Make<IsolateT, Derived, N> + Rehash<Derived>,
    {
        if table.arrow().arrow().cast::<Self>().has_sufficient_capacity_to_add(n) {
            return table;
        }
        let capacity = table.arrow().arrow().cast::<HashTableBase>().capacity() as i32;
        let new_nof = (table.arrow().arrow().cast::<HashTableBase>().number_of_elements() as i32).wrapping_add(n);
        let use_old_space = matches!(allocation, AllocationType::Old)
            || (capacity > MIN_CAPACITY_FOR_OLD_GROWTH
                && !HeapLayout::in_young_generation_heap_object(table.deref().base));
        let new_table = <Self as Make<IsolateT, Derived, N>>::make(
            isolate,
            new_nof as u32,
            if use_old_space { AllocationType::Old } else { AllocationType::Young },
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        );
        <Self as Rehash<Derived>>::rehash(&table.arrow().arrow().cast::<Self>(), new_table.deref());
        new_table
    }

    /// Like ensure_capacity, but returns an empty handle instead of reporting a
    /// fatal OOM error when the maximum table capacity is exceeded.
    pub unsafe fn try_ensure_capacity<const N: u32>(
        isolate: Ptr<Isolate>,
        table: DirectHandle<Derived>,
        n: i32,
        allocation: AllocationType,
    ) -> MaybeDirectHandle<Derived>
    where
        Self: NewInternal<Isolate, Derived> + Rehash<Derived>,
    {
        if table.arrow().arrow().arrow().cast::<Self>().has_sufficient_capacity_to_add(n) {
            return MaybeDirectHandle::from_direct_handle(table);
        }
        let capacity = table.arrow().arrow().arrow().cast::<HashTableBase>().capacity() as i32;
        let new_nof =
            (table.arrow().arrow().arrow().cast::<HashTableBase>().number_of_elements() as i32).wrapping_add(n);
        let use_old_space = matches!(allocation, AllocationType::Old)
            || (capacity > MIN_CAPACITY_FOR_OLD_GROWTH
                && !HeapLayout::in_young_generation_heap_object(table.deref().base));
        let mut new_table = <DirectHandle<Derived>>::new();
        if !Self::try_new::<Isolate, N>(
            isolate,
            new_nof as u32,
            if use_old_space { AllocationType::Old } else { AllocationType::Young },
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        )
        .to_direct_handle_direct_handle_ptr(new_table.p())
        {
            return MaybeDirectHandle::new();
        }
        <Self as Rehash<Derived>>::rehash(&table.arrow().arrow().arrow().cast::<Self>(), new_table.deref());
        MaybeDirectHandle::from_direct_handle(new_table)
    }

    pub unsafe fn try_ensure_capacity_handle<const N: u32>(
        isolate: Ptr<Isolate>,
        table: Handle_2<Derived>,
        n: i32,
        allocation: AllocationType,
    ) -> MaybeHandle<Derived>
    where
        Self: NewInternal<Isolate, Derived> + Rehash<Derived>,
    {
        if table.arrow().arrow().cast::<Self>().has_sufficient_capacity_to_add(n) {
            return MaybeHandle::from_handle(table);
        }
        let capacity = table.arrow().arrow().cast::<HashTableBase>().capacity() as i32;
        let new_nof = (table.arrow().arrow().cast::<HashTableBase>().number_of_elements() as i32).wrapping_add(n);
        let use_old_space = matches!(allocation, AllocationType::Old)
            || (capacity > MIN_CAPACITY_FOR_OLD_GROWTH
                && !HeapLayout::in_young_generation_heap_object(table.deref().base));
        let mut new_table = Handle_2::<Derived>::new();
        if !Self::try_new::<Isolate, N>(
            isolate,
            new_nof as u32,
            if use_old_space { AllocationType::Old } else { AllocationType::Young },
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        )
        .to(new_table.p())
        {
            return MaybeHandle::new();
        }
        <Self as Rehash<Derived>>::rehash(&table.arrow().arrow().cast::<Self>(), new_table.deref());
        MaybeHandle::from_handle(new_table)
    }

    /// Returns true if this table has sufficient capacity for adding n elements.
    pub unsafe fn has_sufficient_capacity_to_add(&self, number_of_additional_elements: i32) -> bool {
        Self::has_sufficient_capacity_to_add_with_number_of_elements(
            self.capacity() as i32,
            self.number_of_elements() as i32,
            self.number_of_deleted_elements() as i32,
            number_of_additional_elements,
        )
    }

    /// Returns true if a table with the given parameters has sufficient capacity
    /// for adding n elements. Can be used to check hypothetical capacities without
    /// actually allocating a table with that capacity.
    pub unsafe fn has_sufficient_capacity_to_add_with_number_of_elements(
        capacity: i32,
        number_of_elements: i32,
        number_of_deleted_elements: i32,
        number_of_additional_elements: i32,
    ) -> bool {
        let nof = number_of_elements.wrapping_add(number_of_additional_elements);
        // Return true if:
        //   50% is still free after adding number_of_additional_elements elements and
        //   at most 50% of the free elements are deleted elements.
        if nof < capacity && number_of_deleted_elements <= capacity.wrapping_sub(nof) / 2 {
            let needed_free = nof / 2;
            if nof.wrapping_add(needed_free) <= capacity {
                return true;
            }
        }
        false
    }

    /// Computes the capacity a table with the given capacity would need to have
    /// room for the given number of elements, also allowing it to shrink.
    pub unsafe fn compute_capacity_with_shrink(current_capacity: u32, at_least_room_for: u32) -> u32 {
        // Shrink to fit the number of elements if only a quarter of the
        // capacity is filled with elements.
        if at_least_room_for > current_capacity / 4 {
            return current_capacity;
        }
        // Recalculate the smaller capacity actually needed.
        let new_capacity = HashTableBase::compute_capacity(at_least_room_for);
        // DCHECK_GE(new_capacity, at_least_room_for);
        // Don't go lower than room for {MIN_SHRINK_CAPACITY} elements.
        if new_capacity < MIN_SHRINK_CAPACITY as u32 {
            return current_capacity;
        }
        new_capacity
    }

    /// Shrink the hash table.
    pub unsafe fn shrink_direct_handle(
        isolate: Ptr<Isolate>,
        table: DirectHandle<Derived>,
        additional_capacity: i32,
    ) -> DirectHandle<Derived>
    where
        Self: Make<Isolate, Derived, 0> + Rehash<Derived>,
    {
        let new_capacity = Self::compute_capacity_with_shrink(
            table.arrow().arrow().arrow().cast::<HashTableBase>().capacity(),
            table
                .arrow()
                .arrow()
                .arrow()
                .cast::<HashTableBase>()
                .number_of_elements()
                .wrapping_add(additional_capacity as u32),
        );
        if new_capacity == table.arrow().arrow().arrow().cast::<HashTableBase>().capacity() {
            return table;
        }
        // DCHECK_GE(new_capacity, Derived::MIN_SHRINK_CAPACITY);
        let use_old_space = new_capacity > MIN_CAPACITY_FOR_OLD_GROWTH as u32
            && !HeapLayout::in_young_generation_heap_object(table.deref().base);
        let new_table = <DirectHandle<Derived>>::from_handle(<Self as Make<Isolate, Derived, 0>>::make(
            isolate,
            new_capacity,
            if use_old_space { AllocationType::Old } else { AllocationType::Young },
            MinimumCapacity::USE_CUSTOM_MINIMUM_CAPACITY,
        ));
        <Self as Rehash<Derived>>::rehash(&table.arrow().arrow().arrow().cast::<Self>(), new_table.deref());
        new_table
    }

    pub unsafe fn shrink(isolate: Ptr<Isolate>, table: Handle_2<Derived>, additional_capacity: i32) -> Handle_2<Derived>
    where
        Self: Make<Isolate, Derived, 0> + Rehash<Derived>,
    {
        let new_capacity = Self::compute_capacity_with_shrink(
            table.arrow().arrow().cast::<HashTableBase>().capacity(),
            table.arrow().arrow().cast::<HashTableBase>().number_of_elements().wrapping_add(additional_capacity as u32),
        );
        if new_capacity == table.arrow().arrow().cast::<HashTableBase>().capacity() {
            return table;
        }
        // DCHECK_GE(new_capacity, Derived::MIN_SHRINK_CAPACITY);
        let use_old_space = new_capacity > MIN_CAPACITY_FOR_OLD_GROWTH as u32
            && !HeapLayout::in_young_generation_heap_object(table.deref().base);
        let new_table = <Self as Make<Isolate, Derived, 0>>::make(
            isolate,
            new_capacity,
            if use_old_space { AllocationType::Old } else { AllocationType::Young },
            MinimumCapacity::USE_CUSTOM_MINIMUM_CAPACITY,
        );
        <Self as Rehash<Derived>>::rehash(&table.arrow().arrow().cast::<Self>(), new_table.deref());
        new_table
    }

    /// Find the entry at which to insert element with the given key that
    /// has the given hash value.
    pub unsafe fn find_insertion_entry_read_only_roots<const N: i32, const M: i32>(
        &self,
        roots: ReadOnlyRoots,
        hash: u32,
    ) -> InternalIndex
    where
        Self: FirstProbe,
    {
        let capacity = self.capacity();
        let mut count: u32 = 1;
        // ensure_capacity will guarantee the hash table is never full.
        let mut entry = <Self as FirstProbe>::first_probe(hash, capacity);
        loop {
            if !Self::is_key(roots, self.key_at::<N, M>(entry)) {
                return entry;
            }
            entry = HashTableBase::next_probe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }
}

rt::forward!(HashTable<CompilationCacheTable, CompilationCacheShape> as Make<Isolate, CompilationCacheTable, 0>: make(isolate: Ptr<Isolate>, at_least_space_for: u32, allocation: AllocationType, capacity_option: MinimumCapacity) -> Handle_2<CompilationCacheTable> = Self::make);
rt::forward!(HashTable<EphemeronHashTable, EphemeronHashTableShape> as Make<Isolate, EphemeronHashTable, 0>: make(isolate: Ptr<Isolate>, at_least_space_for: u32, allocation: AllocationType, capacity_option: MinimumCapacity) -> Handle_2<EphemeronHashTable> = Self::make);
rt::forward!(HashTable<NameDictionary, NameDictionaryShape> as Make<Isolate, NameDictionary, 0>: make(isolate: Ptr<Isolate>, at_least_space_for: u32, allocation: AllocationType, capacity_option: MinimumCapacity) -> Handle_2<NameDictionary> = Self::make);
rt::forward!(HashTable<NameToIndexHashTable, NameToIndexShape> as Make<Isolate, NameToIndexHashTable, 0>: make(isolate: Ptr<Isolate>, at_least_space_for: u32, allocation: AllocationType, capacity_option: MinimumCapacity) -> Handle_2<NameToIndexHashTable> = Self::make);
rt::forward!(HashTable<NumberDictionary, NumberDictionaryShape> as Make<Isolate, NumberDictionary, 0>: make(isolate: Ptr<Isolate>, at_least_space_for: u32, allocation: AllocationType, capacity_option: MinimumCapacity) -> Handle_2<NumberDictionary> = Self::make);
rt::forward!(HashTable<ObjectHashTable, ObjectHashTableShape> as Make<Isolate, ObjectHashTable, 0>: make(isolate: Ptr<Isolate>, at_least_space_for: u32, allocation: AllocationType, capacity_option: MinimumCapacity) -> Handle_2<ObjectHashTable> = Self::make);
rt::forward!(HashTable<ObjectTwoHashTable, ObjectMultiHashTableShape> as Make<Isolate, ObjectTwoHashTable, 0>: make(isolate: Ptr<Isolate>, at_least_space_for: u32, allocation: AllocationType, capacity_option: MinimumCapacity) -> Handle_2<ObjectTwoHashTable> = Self::make);
rt::forward!(HashTable<RegisteredSymbolTable, RegisteredSymbolTableShape> as Make<Isolate, RegisteredSymbolTable, 0>: make(isolate: Ptr<Isolate>, at_least_space_for: u32, allocation: AllocationType, capacity_option: MinimumCapacity) -> Handle_2<RegisteredSymbolTable> = Self::make);
rt::forward!(HashTable<SimpleNameDictionary, SimpleNameDictionaryShape> as Make<Isolate, SimpleNameDictionary, 0>: make(isolate: Ptr<Isolate>, at_least_space_for: u32, allocation: AllocationType, capacity_option: MinimumCapacity) -> Handle_2<SimpleNameDictionary> = Self::make);
rt::forward!(HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape> as Make<Isolate, SimpleNumberDictionary, 0>: make(isolate: Ptr<Isolate>, at_least_space_for: u32, allocation: AllocationType, capacity_option: MinimumCapacity) -> Handle_2<SimpleNumberDictionary> = Self::make);

impl<Derived: Copy, ShapeT: Copy, const N: u32> Make<LocalIsolate, Derived, N> for HashTable<Derived, ShapeT>
where
    Self: NewInternal<LocalIsolate, Derived>,
{
    #[inline(always)]
    unsafe fn make(
        isolate: Ptr<LocalIsolate>,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle_2<Derived> {
        HashTable::<Derived, ShapeT>::make_local_isolate::<N>(isolate, at_least_space_for, allocation, capacity_option)
    }
}

rt::forward!(HashTable<GlobalDictionary, GlobalDictionaryShape> as Make<Isolate, GlobalDictionary, 0>: make(isolate: Ptr<Isolate>, at_least_space_for: u32, allocation: AllocationType, capacity_option: MinimumCapacity) -> Handle_2<GlobalDictionary> = Self::make_isolate);
rt::forward!(HashTable<ObjectHashSet, ObjectHashSetShape> as Make<Isolate, ObjectHashSet, 0>: make(isolate: Ptr<Isolate>, at_least_space_for: u32, allocation: AllocationType, capacity_option: MinimumCapacity) -> Handle_2<ObjectHashSet> = Self::make_isolate);
rt::forward!(HashTable<StringSet, StringSetShape> as Make<Isolate, StringSet, 0>: make(isolate: Ptr<Isolate>, at_least_space_for: u32, allocation: AllocationType, capacity_option: MinimumCapacity) -> Handle_2<StringSet> = Self::make_isolate);

pub trait NewInternal<IsolateT, Derived>: Sized {
    unsafe fn new_internal(isolate: Ptr<IsolateT>, capacity: u32, allocation: AllocationType) -> Handle_2<Derived>;
}

pub trait GetMap: Sized {
    unsafe fn get_map(roots: Ptr<RootsTable>) -> DirectHandle<Map>;
}

impl HashTable<EphemeronHashTable, EphemeronHashTableShape> {
    pub unsafe fn new_internal_ephemeron_hash_table_isolate(
        isolate: Ptr<Isolate>,
        capacity: u32,
        allocation: AllocationType,
    ) -> Handle_2<EphemeronHashTable> {
        let factory = isolate.factory();
        let length =
            Self::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(InternalIndex::new(capacity as usize));
        // DCHECK_GE(length, 0);
        let array = factory.new_fixed_array_with_map::<Isolate>(
            DirectHandle::from_handle(EphemeronHashTable::get_map(isolate.roots_table())),
            length as u32,
            allocation,
        );
        let table = cast::<EphemeronHashTable, FixedArray, _, Handle_2<EphemeronHashTable>>(array);
        let raw_table = table.deref();
        raw_table.set_number_of_elements(0);
        raw_table.set_number_of_deleted_elements(0);
        raw_table.set_capacity(capacity);
        table
    }

    pub unsafe fn new_internal_ephemeron_hash_table_local_isolate(
        isolate: Ptr<LocalIsolate>,
        capacity: u32,
        allocation: AllocationType,
    ) -> Handle_2<EphemeronHashTable> {
        let factory = isolate.factory();
        let length =
            Self::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(InternalIndex::new(capacity as usize));
        // DCHECK_GE(length, 0);
        let array = factory.new_fixed_array_with_map::<LocalIsolate>(
            DirectHandle::from_handle(EphemeronHashTable::get_map(isolate.roots_table())),
            length as u32,
            allocation,
        );
        let table = cast::<EphemeronHashTable, FixedArray, _, Handle_2<EphemeronHashTable>>(array);
        let raw_table = table.deref();
        raw_table.set_number_of_elements(0);
        raw_table.set_number_of_deleted_elements(0);
        raw_table.set_capacity(capacity);
        table
    }

    pub unsafe fn rehash_with_new_table_ephemeron_hash_table(&self, new_table: Tagged<EphemeronHashTable>) {
        let no_gc = DisallowGarbageCollection::new();
        rt::object!(WriteBarrierModeScope, mut mode = new_table.get_write_barrier_mode(no_gc));
        // DCHECK_LT(NumberOfElements(), new_table->capacity());
        // Copy prefix to new array.
        for i in HashTableBase::PREFIX_START_INDEX..ELEMENTS_START_INDEX {
            new_table.set_value(i as u32, self.get(i as u32), mode.deref());
        }
        // Rehash the elements.
        let roots = get_read_only_roots();
        let range = self.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let from_index = Self::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(i) as u32;
                let k = self.get(from_index);
                if !Self::is_key(roots, k) {
                    break 'next;
                }
                let hash = ObjectHashTableShapeBase::hash_for_object(roots, k);
                let insertion_index = Self::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(
                    new_table
                        .find_insertion_entry_read_only_roots::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(roots, hash),
                ) as u32;
                new_table.set_key_with_mode(insertion_index as i32, self.get(from_index), mode.deref());
                for j in 1..ObjectHashTableShapeBase::ENTRY_SIZE {
                    new_table.set_value(
                        insertion_index.wrapping_add(j as u32),
                        self.get(from_index.wrapping_add(j as u32)),
                        mode.deref(),
                    );
                }
            }
            begin.inc();
        }
        new_table.set_number_of_elements(self.number_of_elements() as i32);
        new_table.set_number_of_deleted_elements(0);
    }

    pub unsafe fn swap_ephemeron_hash_table(
        &self,
        entry1: InternalIndex,
        entry2: InternalIndex,
        mode: WriteBarrierMode,
    ) {
        let index1 = Self::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(entry1);
        let index2 = Self::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(entry2);
        let mut temp = rt::room!([TaggedObject; 2]);
        rt::construct_array(temp.p().cast::<TaggedObject>(), rt::len(temp.p()), |e_1| *e_1.m() = TaggedObject::new());
        let self_ = self.p().cast::<EphemeronHashTable>();
        for j in 0..ObjectHashTableShapeBase::ENTRY_SIZE {
            *temp.p().cast::<TaggedObject>().offset(j as isize).m() = self.get(index1.wrapping_add(j) as u32);
        }
        self_.set_key_with_mode(index1, self.get(index2 as u32), mode);
        for j in 1..ObjectHashTableShapeBase::ENTRY_SIZE {
            self.set_value(index1.wrapping_add(j) as u32, self.get(index2.wrapping_add(j) as u32), mode);
        }
        self_.set_key_with_mode(index2, temp[0], mode);
        for j in 1..ObjectHashTableShapeBase::ENTRY_SIZE {
            self.set_value(index2.wrapping_add(j) as u32, *temp.p().cast::<TaggedObject>().offset(j as isize), mode);
        }
    }

    pub unsafe fn rehash_ephemeron_hash_table(&self) {
        let no_gc = DisallowGarbageCollection::new();
        rt::object!(WriteBarrierModeScope, mut mode = self.get_write_barrier_mode(no_gc));
        let roots = ReadOnlyHeap::early_get_read_only_roots(TaggedHeapObject::from_heap_object(
            self.base.base.base.base.base.p(),
        ));
        let capacity = self.capacity();
        let mut done = false;
        let mut probe: i32 = 1;
        while !done {
            // All elements at entries given by one of the first _probe_ probes
            // are placed correctly. Other elements might need to be moved.
            done = true;
            // {current} is advanced manually below, when appropriate.
            let current = InternalIndex::new(0);
            while current.raw_value() < capacity as usize {
                let current_key = self.key_at::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(current);
                if !Self::is_key_early_read_only_roots(roots, current_key) {
                    current.inc(); // Advance to next entry.
                    continue;
                }
                let target = self.entry_for_probe::<ObjectHashTableShapeBase>(roots.base, current_key, probe, current);
                if current.eq(target) {
                    current.inc(); // Advance to next entry.
                    continue;
                }
                let target_key = self.key_at::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(target);
                if !Self::is_key_early_read_only_roots(roots, target_key)
                    || self
                        .entry_for_probe::<ObjectHashTableShapeBase>(roots.base, target_key, probe, target)
                        .ne(target)
                {
                    // Put the current element into the correct position.
                    self.swap_ephemeron_hash_table(current, target, mode.deref());
                    // The other element will be processed on the next iteration,
                    // so don't advance {current} here!
                } else {
                    // The place for the current element is occupied. Leave the element
                    // for the next probe.
                    done = false;
                    current.inc(); // Advance to next entry.
                }
            }
            probe = probe.wrapping_add(1);
        }
        // Wipe deleted entries.
        let the_hole = Tagged::from_tagged_read_only(roots.the_hole_value());
        let undefined = roots.undefined_value().base.base;
        let self_ = self.p().cast::<EphemeronHashTable>();
        let range = InternalIndexRange::new(capacity as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let current = begin.deref();
            if self.key_at::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(current).eq(the_hole.base.base) {
                self_.set_key_with_mode(
                    Self::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(current) + ENTRY_KEY_INDEX,
                    TaggedObject::from_tagged_impl(undefined.base),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
            }
            begin.inc();
        }
        self.set_number_of_deleted_elements(0);
    }
}

rt::forward!(HashTable<CompilationCacheTable, CompilationCacheShape> as NewInternal<Isolate, CompilationCacheTable>: new_internal(isolate: Ptr<Isolate>, capacity: u32, allocation: AllocationType) -> Handle_2<CompilationCacheTable> = Self::new_internal::<{ HashTable::<CompilationCacheTable, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<CompilationCacheTable, CompilationCacheShape>::ELEMENTS_START_INDEX }, HashTable<CompilationCacheTable, CompilationCacheShape>>);
rt::forward!(HashTable<GlobalDictionary, GlobalDictionaryShape> as NewInternal<Isolate, GlobalDictionary>: new_internal(isolate: Ptr<Isolate>, capacity: u32, allocation: AllocationType) -> Handle_2<GlobalDictionary> = Self::new_internal::<{ HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }, GlobalDictionary>);
rt::forward!(HashTable<NameDictionary, NameDictionaryShape> as NewInternal<Isolate, NameDictionary>: new_internal(isolate: Ptr<Isolate>, capacity: u32, allocation: AllocationType) -> Handle_2<NameDictionary> = Self::new_internal::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, NameDictionary>);
rt::forward!(HashTable<NameToIndexHashTable, NameToIndexShape> as NewInternal<Isolate, NameToIndexHashTable>: new_internal(isolate: Ptr<Isolate>, capacity: u32, allocation: AllocationType) -> Handle_2<NameToIndexHashTable> = Self::new_internal::<{ HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE }, { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX }, NameToIndexHashTable>);
rt::forward!(HashTable<NumberDictionary, NumberDictionaryShape> as NewInternal<Isolate, NumberDictionary>: new_internal(isolate: Ptr<Isolate>, capacity: u32, allocation: AllocationType) -> Handle_2<NumberDictionary> = Self::new_internal::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, NumberDictionary>);
rt::forward!(HashTable<ObjectHashSet, ObjectHashSetShape> as NewInternal<Isolate, ObjectHashSet>: new_internal(isolate: Ptr<Isolate>, capacity: u32, allocation: AllocationType) -> Handle_2<ObjectHashSet> = Self::new_internal::<{ HashTable::<ObjectHashSet, ObjectHashSetShape>::ENTRY_SIZE }, { HashTable::<ObjectHashSet, ObjectHashSetShape>::ELEMENTS_START_INDEX }, HashTable<ObjectHashSet, ObjectHashSetShape>>);
rt::forward!(HashTable<ObjectHashTable, ObjectHashTableShape> as NewInternal<Isolate, ObjectHashTable>: new_internal(isolate: Ptr<Isolate>, capacity: u32, allocation: AllocationType) -> Handle_2<ObjectHashTable> = Self::new_internal::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }, HashTable<ObjectHashTable, ObjectHashTableShape>>);
rt::forward!(HashTable<ObjectTwoHashTable, ObjectMultiHashTableShape> as NewInternal<Isolate, ObjectTwoHashTable>: new_internal(isolate: Ptr<Isolate>, capacity: u32, allocation: AllocationType) -> Handle_2<ObjectTwoHashTable> = Self::new_internal::<{ HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::ENTRY_SIZE }, { ELEMENTS_START_INDEX }, HashTable<ObjectTwoHashTable, ObjectMultiHashTableShape>>);
rt::forward!(HashTable<RegisteredSymbolTable, RegisteredSymbolTableShape> as NewInternal<Isolate, RegisteredSymbolTable>: new_internal(isolate: Ptr<Isolate>, capacity: u32, allocation: AllocationType) -> Handle_2<RegisteredSymbolTable> = Self::new_internal::<{ HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ENTRY_SIZE }, { HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ELEMENTS_START_INDEX }, RegisteredSymbolTable>);
rt::forward!(HashTable<SimpleNameDictionary, SimpleNameDictionaryShape> as NewInternal<Isolate, SimpleNameDictionary>: new_internal(isolate: Ptr<Isolate>, capacity: u32, allocation: AllocationType) -> Handle_2<SimpleNameDictionary> = Self::new_internal::<{ HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ELEMENTS_START_INDEX }, SimpleNameDictionary>);
rt::forward!(HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape> as NewInternal<Isolate, SimpleNumberDictionary>: new_internal(isolate: Ptr<Isolate>, capacity: u32, allocation: AllocationType) -> Handle_2<SimpleNumberDictionary> = Self::new_internal::<{ HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, SimpleNumberDictionary>);
rt::forward!(HashTable<StringSet, StringSetShape> as NewInternal<Isolate, StringSet>: new_internal(isolate: Ptr<Isolate>, capacity: u32, allocation: AllocationType) -> Handle_2<StringSet> = Self::new_internal::<{ HashTable::<StringSet, StringSetShape>::ENTRY_SIZE }, { HashTable::<StringSet, StringSetShape>::ELEMENTS_START_INDEX }, HashTable<StringSet, StringSetShape>>);
rt::forward!(HashTable<CompilationCacheTable, CompilationCacheShape> as NewInternal<LocalIsolate, CompilationCacheTable>: new_internal(isolate: Ptr<LocalIsolate>, capacity: u32, allocation: AllocationType) -> Handle_2<CompilationCacheTable> = Self::new_internal_local_isolate::<{ HashTable::<CompilationCacheTable, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<CompilationCacheTable, CompilationCacheShape>::ELEMENTS_START_INDEX }, HashTable<CompilationCacheTable, CompilationCacheShape>>);
rt::forward!(HashTable<GlobalDictionary, GlobalDictionaryShape> as NewInternal<LocalIsolate, GlobalDictionary>: new_internal(isolate: Ptr<LocalIsolate>, capacity: u32, allocation: AllocationType) -> Handle_2<GlobalDictionary> = Self::new_internal_local_isolate::<{ HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }, GlobalDictionary>);
rt::forward!(HashTable<NameDictionary, NameDictionaryShape> as NewInternal<LocalIsolate, NameDictionary>: new_internal(isolate: Ptr<LocalIsolate>, capacity: u32, allocation: AllocationType) -> Handle_2<NameDictionary> = Self::new_internal_local_isolate::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, NameDictionary>);
rt::forward!(HashTable<NameToIndexHashTable, NameToIndexShape> as NewInternal<LocalIsolate, NameToIndexHashTable>: new_internal(isolate: Ptr<LocalIsolate>, capacity: u32, allocation: AllocationType) -> Handle_2<NameToIndexHashTable> = Self::new_internal_local_isolate::<{ HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE }, { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX }, NameToIndexHashTable>);
rt::forward!(HashTable<NumberDictionary, NumberDictionaryShape> as NewInternal<LocalIsolate, NumberDictionary>: new_internal(isolate: Ptr<LocalIsolate>, capacity: u32, allocation: AllocationType) -> Handle_2<NumberDictionary> = Self::new_internal_local_isolate::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, NumberDictionary>);
rt::forward!(HashTable<ObjectHashSet, ObjectHashSetShape> as NewInternal<LocalIsolate, ObjectHashSet>: new_internal(isolate: Ptr<LocalIsolate>, capacity: u32, allocation: AllocationType) -> Handle_2<ObjectHashSet> = Self::new_internal_local_isolate::<{ HashTable::<ObjectHashSet, ObjectHashSetShape>::ENTRY_SIZE }, { HashTable::<ObjectHashSet, ObjectHashSetShape>::ELEMENTS_START_INDEX }, HashTable<ObjectHashSet, ObjectHashSetShape>>);
rt::forward!(HashTable<ObjectHashTable, ObjectHashTableShape> as NewInternal<LocalIsolate, ObjectHashTable>: new_internal(isolate: Ptr<LocalIsolate>, capacity: u32, allocation: AllocationType) -> Handle_2<ObjectHashTable> = Self::new_internal_local_isolate::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }, HashTable<ObjectHashTable, ObjectHashTableShape>>);
rt::forward!(HashTable<ObjectTwoHashTable, ObjectMultiHashTableShape> as NewInternal<LocalIsolate, ObjectTwoHashTable>: new_internal(isolate: Ptr<LocalIsolate>, capacity: u32, allocation: AllocationType) -> Handle_2<ObjectTwoHashTable> = Self::new_internal_local_isolate::<{ HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::ENTRY_SIZE }, { ELEMENTS_START_INDEX }, HashTable<ObjectTwoHashTable, ObjectMultiHashTableShape>>);
rt::forward!(HashTable<RegisteredSymbolTable, RegisteredSymbolTableShape> as NewInternal<LocalIsolate, RegisteredSymbolTable>: new_internal(isolate: Ptr<LocalIsolate>, capacity: u32, allocation: AllocationType) -> Handle_2<RegisteredSymbolTable> = Self::new_internal_local_isolate::<{ HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ENTRY_SIZE }, { HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ELEMENTS_START_INDEX }, RegisteredSymbolTable>);
rt::forward!(HashTable<SimpleNameDictionary, SimpleNameDictionaryShape> as NewInternal<LocalIsolate, SimpleNameDictionary>: new_internal(isolate: Ptr<LocalIsolate>, capacity: u32, allocation: AllocationType) -> Handle_2<SimpleNameDictionary> = Self::new_internal_local_isolate::<{ HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ELEMENTS_START_INDEX }, SimpleNameDictionary>);
rt::forward!(HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape> as NewInternal<LocalIsolate, SimpleNumberDictionary>: new_internal(isolate: Ptr<LocalIsolate>, capacity: u32, allocation: AllocationType) -> Handle_2<SimpleNumberDictionary> = Self::new_internal_local_isolate::<{ HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, SimpleNumberDictionary>);
rt::forward!(HashTable<StringSet, StringSetShape> as NewInternal<LocalIsolate, StringSet>: new_internal(isolate: Ptr<LocalIsolate>, capacity: u32, allocation: AllocationType) -> Handle_2<StringSet> = Self::new_internal_local_isolate::<{ HashTable::<StringSet, StringSetShape>::ENTRY_SIZE }, { HashTable::<StringSet, StringSetShape>::ELEMENTS_START_INDEX }, HashTable<StringSet, StringSetShape>>);
rt::forward!(HashTable<EphemeronHashTable, EphemeronHashTableShape> as NewInternal<Isolate, EphemeronHashTable>: new_internal(isolate: Ptr<Isolate>, capacity: u32, allocation: AllocationType) -> Handle_2<EphemeronHashTable> = Self::new_internal_ephemeron_hash_table_isolate);
rt::forward!(HashTable<EphemeronHashTable, EphemeronHashTableShape> as NewInternal<LocalIsolate, EphemeronHashTable>: new_internal(isolate: Ptr<LocalIsolate>, capacity: u32, allocation: AllocationType) -> Handle_2<EphemeronHashTable> = Self::new_internal_ephemeron_hash_table_local_isolate);

pub trait HashForObject: Sized {
    unsafe fn hash_for_object(roots: ReadOnlyRoots, other: TaggedObject) -> u32;
}

rt::forward!(HashTable<CompilationCacheTable, CompilationCacheShape> as Rehash<CompilationCacheTable>: rehash(&self, new_table: Tagged<CompilationCacheTable>) = Self::rehash_with_new_table::<{ HashTable::<CompilationCacheTable, CompilationCacheShape>::ELEMENTS_START_INDEX }, { HashTable::<CompilationCacheTable, CompilationCacheShape>::ENTRY_SIZE }, CompilationCacheShape, { CompilationCacheShape::ENTRY_SIZE }>);
rt::forward!(HashTable<GlobalDictionary, GlobalDictionaryShape> as Rehash<GlobalDictionary>: rehash(&self, new_table: Tagged<GlobalDictionary>) = Self::rehash_with_new_table::<{ HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, GlobalDictionaryShape, { GlobalDictionaryShape::ENTRY_SIZE }>);
rt::forward!(HashTable<NameDictionary, NameDictionaryShape> as Rehash<NameDictionary>: rehash(&self, new_table: Tagged<NameDictionary>) = Self::rehash_with_new_table::<{ HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, BaseNameDictionaryShape, { NameDictionaryShape::ENTRY_SIZE }>);
rt::forward!(HashTable<NameToIndexHashTable, NameToIndexShape> as Rehash<NameToIndexHashTable>: rehash(&self, new_table: Tagged<NameToIndexHashTable>) = Self::rehash_with_new_table::<{ HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX }, { HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE }, NameToIndexShape, { NameToIndexShape::ENTRY_SIZE }>);
rt::forward!(HashTable<NumberDictionary, NumberDictionaryShape> as Rehash<NumberDictionary>: rehash(&self, new_table: Tagged<NumberDictionary>) = Self::rehash_with_new_table::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, NumberDictionaryBaseShape, { NumberDictionaryShape::ENTRY_SIZE }>);
rt::forward!(HashTable<ObjectHashSet, ObjectHashSetShape> as Rehash<ObjectHashSet>: rehash(&self, new_table: Tagged<ObjectHashSet>) = Self::rehash_with_new_table::<{ HashTable::<ObjectHashSet, ObjectHashSetShape>::ELEMENTS_START_INDEX }, { HashTable::<ObjectHashSet, ObjectHashSetShape>::ENTRY_SIZE }, ObjectHashTableShapeBase, { ObjectHashSetShape::ENTRY_SIZE }>);
rt::forward!(HashTable<ObjectHashTable, ObjectHashTableShape> as Rehash<ObjectHashTable>: rehash(&self, new_table: Tagged<ObjectHashTable>) = Self::rehash_with_new_table::<{ ELEMENTS_START_INDEX }, { ENTRY_SIZE }, ObjectHashTableShapeBase, { ObjectHashTableShapeBase::ENTRY_SIZE }>);
rt::forward!(HashTable<ObjectTwoHashTable, ObjectMultiHashTableShape> as Rehash<ObjectTwoHashTable>: rehash(&self, new_table: Tagged<ObjectTwoHashTable>) = Self::rehash_with_new_table::<{ ELEMENTS_START_INDEX }, { HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::ENTRY_SIZE }, ObjectHashTableShapeBase, { ObjectMultiHashTableShape::ENTRY_SIZE }>);
rt::forward!(HashTable<RegisteredSymbolTable, RegisteredSymbolTableShape> as Rehash<RegisteredSymbolTable>: rehash(&self, new_table: Tagged<RegisteredSymbolTable>) = Self::rehash_with_new_table::<{ HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ELEMENTS_START_INDEX }, { HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ENTRY_SIZE }, RegisteredSymbolTableShape, { RegisteredSymbolTableShape::ENTRY_SIZE }>);
rt::forward!(HashTable<SimpleNameDictionary, SimpleNameDictionaryShape> as Rehash<SimpleNameDictionary>: rehash(&self, new_table: Tagged<SimpleNameDictionary>) = Self::rehash_with_new_table::<{ HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ELEMENTS_START_INDEX }, { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ENTRY_SIZE }, BaseNameDictionaryShape, { SimpleNameDictionaryShape::ENTRY_SIZE }>);
rt::forward!(HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape> as Rehash<SimpleNumberDictionary>: rehash(&self, new_table: Tagged<SimpleNumberDictionary>) = Self::rehash_with_new_table::<{ HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, NumberDictionaryBaseShape, { SimpleNumberDictionaryShape::ENTRY_SIZE }>);
rt::forward!(HashTable<StringSet, StringSetShape> as Rehash<StringSet>: rehash(&self, new_table: Tagged<StringSet>) = Self::rehash_with_new_table::<{ HashTable::<StringSet, StringSetShape>::ELEMENTS_START_INDEX }, { HashTable::<StringSet, StringSetShape>::ENTRY_SIZE }, StringSetShape, { StringSetShape::ENTRY_SIZE }>);
rt::forward!(HashTable<EphemeronHashTable, EphemeronHashTableShape> as Rehash<EphemeronHashTable>: rehash(&self, new_table: Tagged<EphemeronHashTable>) = Self::rehash_with_new_table_ephemeron_hash_table);

pub trait Make<IsolateT, Derived, const N: u32>: Sized {
    unsafe fn make(
        isolate: Ptr<IsolateT>,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle_2<Derived>;
}

pub trait Rehash<Derived>: Sized {
    unsafe fn rehash(&self, new_table: Tagged<Derived>);
}

impl<Derived: Copy, ShapeT: Copy> Shrink<DirectHandle<Derived>> for HashTable<Derived, ShapeT>
where
    Self: Make<Isolate, Derived, 0> + Rehash<Derived>,
{
    #[inline(always)]
    unsafe fn shrink(
        isolate: Ptr<Isolate>,
        table: DirectHandle<Derived>,
        additional_capacity: i32,
    ) -> DirectHandle<Derived> {
        HashTable::<Derived, ShapeT>::shrink_direct_handle(isolate, table, additional_capacity)
    }
}

impl<Derived: Copy, ShapeT: Copy> Shrink<Handle_2<Derived>> for HashTable<Derived, ShapeT>
where
    Self: Make<Isolate, Derived, 0> + Rehash<Derived>,
{
    #[inline(always)]
    unsafe fn shrink(isolate: Ptr<Isolate>, table: Handle_2<Derived>, additional_capacity: i32) -> Handle_2<Derived> {
        HashTable::<Derived, ShapeT>::shrink(isolate, table, additional_capacity)
    }
}

impl GlobalDictionary {
    pub unsafe fn try_find_property_cell_for_concurrent_lookup_iterator(
        &self,
        isolate: Ptr<Isolate>,
        name: DirectHandle<Name>,
        tag: RelaxedLoadTag,
    ) -> optional_3<Tagged<PropertyCell>> {
        // This reimplements HashTable::FindEntry for use in a concurrent setting.
        // 1) Atomic loads.
        // 2) is_pending_allocation checks.
        // 3) Return the PropertyCell value instead of the InternalIndex to avoid a
        //   repeated load (unsafe with concurrent modifications).

        let roots = ReadOnlyRoots::from_isolate(isolate);
        let hash = BaseNameDictionaryShape::hash(roots, name) as i32;
        let capacity = self.capacity();
        let mut count: u32 = 1;
        let undefined = TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base);
        let the_hole = TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base);
        // ensure_capacity will guarantee the hash table is never full.
        let mut entry = HashTable::<Self, GlobalDictionaryShape>::first_probe::<
            { DO_HASH_SPREADING },
            { dictionary::HASH_BITS },
        >(hash as u32, capacity);
        loop {
            'next: {
                let element = self.key_at_with_tag::<{ HashTable::<Self, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<Self, GlobalDictionaryShape>::ELEMENTS_START_INDEX }>(entry, RELAXED_LOAD);
                if isolate.heap_mut().is_pending_allocation_object(element) {
                    return optional_3::new();
                }
                if element.eq(undefined.base) {
                    return optional_3::new();
                }
                if GlobalDictionaryShape::MATCH_NEEDS_HOLE_CHECK && element.eq(the_hole.base) {
                    break 'next;
                }
                if !GlobalDictionaryShape::is_match(name, element) {
                    break 'next;
                }
                check!(is_property_cell(element), c"IsPropertyCell(element)");
                return optional_3::from_value(cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(element));
            }
            entry = HashTableBase::next_probe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }
}

impl StringSet {
    pub unsafe fn make(isolate: Ptr<Isolate>) -> Handle_2<Self> {
        HashTable::<Self, StringSetShape>::make_isolate(
            isolate,
            0,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        )
    }

    pub unsafe fn add(
        isolate: Ptr<Isolate>,
        mut stringset: Handle_2<Self>,
        name: DirectHandle<String>,
    ) -> Handle_2<Self> {
        if !stringset.has(isolate, name) {
            stringset = HashTable::<Self, StringSetShape>::ensure_capacity::<_, 0>(
                isolate,
                stringset,
                1,
                AllocationType::Young,
            );
            let hash = StringSetShape::hash(ReadOnlyRoots::from_isolate(isolate), name.deref());
            let entry = stringset.find_insertion_entry::<Isolate, { HashTable::<Self, StringSetShape>::ENTRY_SIZE }, { HashTable::<Self, StringSetShape>::ELEMENTS_START_INDEX }>(isolate, hash);
            stringset.set_value(
                HashTable::<Self, StringSetShape>::entry_to_index::<
                    { HashTable::<Self, StringSetShape>::ENTRY_SIZE },
                    { HashTable::<Self, StringSetShape>::ELEMENTS_START_INDEX },
                >(entry) as u32,
                TaggedObject::from_tagged_impl(name.deref().base.base),
                DEFAULT_MODE,
            );
            stringset.element_added();
        }
        stringset
    }

    pub unsafe fn has(&self, isolate: Ptr<Isolate>, name: DirectHandle<String>) -> bool {
        self.find_entry::<Isolate, Tagged<String>, { HashTable::<Self, StringSetShape>::ENTRY_SIZE }, { HashTable::<Self, StringSetShape>::ELEMENTS_START_INDEX }, { StringSetShape::MATCH_NEEDS_HOLE_CHECK }, StringSetShape, StringSetShape>(isolate, name.deref()).is_found()
    }
}

impl RegisteredSymbolTable {
    pub unsafe fn add(
        isolate: Ptr<Isolate>,
        mut table: Handle_2<Self>,
        key: DirectHandle<String>,
        symbol: DirectHandle<Symbol>,
    ) -> Handle_2<Self> {
        // Validate that the key is absent.
        table = HashTable::<Self, RegisteredSymbolTableShape>::ensure_capacity::<_, 0>(
            isolate,
            table,
            1,
            AllocationType::Young,
        );
        let hash = RegisteredSymbolTableShape::hash(ReadOnlyRoots::from_isolate(isolate), key);
        let entry = table.find_insertion_entry::<Isolate, { HashTable::<Self, RegisteredSymbolTableShape>::ENTRY_SIZE }, { HashTable::<Self, RegisteredSymbolTableShape>::ELEMENTS_START_INDEX }>(isolate, hash);
        table.set_value(
            HashTable::<Self, RegisteredSymbolTableShape>::entry_to_index::<
                { HashTable::<Self, RegisteredSymbolTableShape>::ENTRY_SIZE },
                { HashTable::<Self, RegisteredSymbolTableShape>::ELEMENTS_START_INDEX },
            >(entry) as u32,
            TaggedObject::from_tagged_impl(key.deref().base.base),
            DEFAULT_MODE,
        );
        table.set_value(
            Self::entry_to_value_index(entry) as u32,
            TaggedObject::from_tagged_impl(symbol.deref().base.base),
            DEFAULT_MODE,
        );
        table.element_added();
        table
    }
}

impl<Derived: Copy, Shape: Copy> BaseNameDictionary<Derived, Shape> {
    /// Creates a new dictionary.
    pub unsafe fn make<IsolateT: Copy, const N: u32, const M: i32>(
        isolate: Ptr<IsolateT>,
        at_least_space_for: i32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle_2<Derived>
    where
        HashTable<Derived, Shape>: Make<IsolateT, Derived, N>,
    {
        // DCHECK_LE(0, at_least_space_for);
        let dict = <HashTable<Derived, Shape> as Make<IsolateT, Derived, N>>::make(
            isolate,
            at_least_space_for as u32,
            allocation,
            capacity_option,
        );
        dict.arrow().arrow().cast::<Self>().set_hash::<M>(PropertyArray::NO_HASH_SENTINEL);
        dict.arrow().arrow().cast::<Self>().set_next_enumeration_index(PropertyDetails::INITIAL_INDEX);
        dict
    }

    /// Allocate the next enumeration index. Possibly updates all enumeration
    /// indices in the table.
    pub unsafe fn next_enumeration_index_with_isolate<
        const N: i32,
        const M: i32,
        T: Copy,
        U: Copy,
        V: Copy,
        const K: i32,
        const L: i32,
        const N2: i32,
    >(
        isolate: Ptr<Isolate>,
        dictionary: DirectHandle<Derived>,
    ) -> i32
    where
        T: Unwrap,
        Dictionary<Derived, Shape>: DetailsAt,
        U: DetailsAtPut<Derived, V, K, L, N2>,
    {
        let mut index = dictionary.arrow().arrow().arrow().cast::<Self>().next_enumeration_index();
        // Check whether the next enumeration index is valid.
        if !PropertyDetails::is_valid_index(index) {
            // If not, we generate new indices for the properties.
            let iteration_order = Self::iteration_indices::<N, M, T>(isolate, dictionary);
            let length = *Ptr::to(&mut iteration_order.ulength()).value_move();
            // DCHECK_LE(length, dictionary->NumberOfElements());
            // Iterate over the dictionary using the enumeration order and update
            // the dictionary with new enumeration indices.
            for i in 0..length {
                let internal_index = InternalIndex::new(Smi::to_int(iteration_order.get(i)) as usize);
                // DCHECK(dictionary->is_key(get_read_only_roots(), dictionary->KeyAt(internal_index)));
                let enum_index = PropertyDetails::INITIAL_INDEX.wrapping_add(i as i32);
                let details = <Dictionary<Derived, Shape> as DetailsAt>::details_at(
                    &dictionary.arrow().arrow().arrow().cast::<Dictionary<Derived, Shape>>(),
                    internal_index,
                );
                let new_details = details.set_index(enum_index);
                dictionary
                    .arrow()
                    .arrow()
                    .arrow()
                    .cast::<Dictionary<Derived, Shape>>()
                    .details_at_put::<U, V, K, L, N2>(internal_index, new_details);
            }
            index = PropertyDetails::INITIAL_INDEX.wrapping_add(length as i32);
        }
        // Don't update the next enumeration index here, since we might be looking at
        // an immutable empty dictionary.
        index
    }

    pub unsafe fn add_no_update_next_enumeration_index<IsolateT: Copy, T: Copy, const N: u32>(
        isolate: Ptr<IsolateT>,
        dictionary: T,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> T
    where
        Dictionary<Derived, Shape>: Add<IsolateT, T, DirectHandle<Name>, N>,
    {
        // Insert element at empty or deleted entry.
        <Dictionary<Derived, Shape> as Add<IsolateT, T, DirectHandle<Name>, N>>::add(
            isolate, dictionary, key, value, details, entry_out,
        )
    }

    pub unsafe fn add<
        const N: i32,
        const M: i32,
        T: Copy,
        U: Copy,
        V: Copy,
        const K: i32,
        const L: i32,
        const N2: i32,
        const N2_2: u32,
    >(
        isolate: Ptr<Isolate>,
        mut dictionary: DirectHandle<Derived>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        mut details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> MaybeDirectHandle<Derived>
    where
        T: Unwrap,
        Dictionary<Derived, Shape>: DetailsAt + Add<Isolate, DirectHandle<Derived>, DirectHandle<Name>, 0>,
        U: DetailsAtPut<Derived, V, K, L, N2>,
        HashTable<Derived, Shape>: NewInternal<Isolate, Derived> + Rehash<Derived>,
    {
        // Insert element at empty or deleted entry
        // DCHECK_EQ(0, details.dictionary_index());
        // Assign an enumeration index to the property and update
        // set_next_enumeration_index.
        let index = Self::next_enumeration_index_with_isolate::<N, M, T, U, V, K, L, N2>(isolate, dictionary);
        if !PropertyDetails::can_set_index(index) {
            throw_new_error!(isolate, new_range_error(MessageTemplate::TooManyProperties));
        }
        // If the dictionary needs to grow, use try_ensure_capacity to avoid a
        // fatal OOM crash in HashTable::New if the maximum table capacity would
        // be exceeded.  After this, the ensure_capacity inside Dictionary::Add
        // is a no-op.
        if !dictionary.arrow().arrow().arrow().cast::<HashTable<Derived, Shape>>().has_sufficient_capacity_to_add(1) {
            if !HashTable::<Derived, Shape>::try_ensure_capacity::<N2_2>(isolate, dictionary, 1, AllocationType::Young)
                .to(dictionary.p())
            {
                throw_new_error!(isolate, new_range_error(MessageTemplate::TooManyProperties));
            }
        }
        details = details.set_index(index);
        dictionary = Self::add_no_update_next_enumeration_index::<Isolate, DirectHandle<Derived>, 0>(
            isolate, dictionary, key, value, details, entry_out,
        );
        // add_no_update_next_enumeration_index should not have reallocated the dictionary
        // since we ensured capacity above.
        // DCHECK(original_dictionary.is_identical_to(dictionary));
        // Update enumeration index here in order to avoid potential modification of
        // the canonical empty dictionary which lives in read only space.
        dictionary.arrow().arrow().arrow().cast::<Self>().set_next_enumeration_index(index.wrapping_add(1));
        MaybeDirectHandle::from_direct_handle(dictionary)
    }

    pub unsafe fn add_handle<
        const N: i32,
        const M: i32,
        T: Copy,
        U: Copy,
        V: Copy,
        const K: i32,
        const L: i32,
        const N2: i32,
        const N2_2: u32,
    >(
        isolate: Ptr<Isolate>,
        mut dictionary: Handle_2<Derived>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        mut details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> MaybeHandle<Derived>
    where
        T: Unwrap,
        Dictionary<Derived, Shape>: DetailsAt + Add<Isolate, Handle_2<Derived>, DirectHandle<Name>, 0>,
        U: DetailsAtPut<Derived, V, K, L, N2>,
        HashTable<Derived, Shape>: NewInternal<Isolate, Derived> + Rehash<Derived>,
    {
        // Insert element at empty or deleted entry
        // DCHECK_EQ(0, details.dictionary_index());
        // Assign an enumeration index to the property and update
        // set_next_enumeration_index.
        let index = Self::next_enumeration_index_with_isolate::<N, M, T, U, V, K, L, N2>(
            isolate,
            <DirectHandle<Derived>>::from_handle(dictionary),
        );
        if !PropertyDetails::can_set_index(index) {
            throw_new_error_2!(isolate, new_range_error(MessageTemplate::TooManyProperties));
        }
        // If the dictionary needs to grow, use try_ensure_capacity to avoid a
        // fatal OOM crash in HashTable::New if the maximum table capacity would
        // be exceeded.  After this, the ensure_capacity inside Dictionary::Add
        // is a no-op.
        if !dictionary.arrow().arrow().cast::<HashTable<Derived, Shape>>().has_sufficient_capacity_to_add(1) {
            if !HashTable::<Derived, Shape>::try_ensure_capacity_handle::<N2_2>(
                isolate,
                dictionary,
                1,
                AllocationType::Young,
            )
            .to(dictionary.p())
            {
                throw_new_error_2!(isolate, new_range_error(MessageTemplate::TooManyProperties));
            }
        }
        details = details.set_index(index);
        dictionary = Self::add_no_update_next_enumeration_index::<Isolate, Handle_2<Derived>, 0>(
            isolate, dictionary, key, value, details, entry_out,
        );
        // add_no_update_next_enumeration_index should not have reallocated the dictionary
        // since we ensured capacity above.
        // DCHECK(original_dictionary.is_identical_to(dictionary));
        // Update enumeration index here in order to avoid potential modification of
        // the canonical empty dictionary which lives in read only space.
        dictionary.arrow().arrow().cast::<Self>().set_next_enumeration_index(index.wrapping_add(1));
        MaybeHandle::from_handle(dictionary)
    }

    /// Return the key indices sorted by its enumeration index.
    pub unsafe fn iteration_indices<const N: i32, const M: i32, T: Copy>(
        isolate: Ptr<Isolate>,
        dictionary: DirectHandle<Derived>,
    ) -> DirectHandle<FixedArray>
    where
        T: Unwrap,
        Dictionary<Derived, Shape>: DetailsAt,
    {
        let array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            dictionary.arrow().arrow().arrow().cast::<HashTableBase>().number_of_elements(),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let mut array_size: i32 = 0;
        let raw_dictionary = dictionary.deref();
        let range = dictionary.arrow().arrow().arrow().cast::<HashTableBase>().iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let mut k = TaggedObject::new();
                if !raw_dictionary.arrow().cast::<HashTable<Derived, Shape>>().to_key_read_only_roots::<N, M, T>(
                    roots,
                    i,
                    k.p(),
                ) {
                    break 'next;
                }
                array.set(array_size as u32, Smi::from_int(i.as_int()));
                array_size = array_size.wrapping_add(1);
            }
            begin.inc();
        }
        // The global dictionary doesn't track its deletion count, so we may iterate
        // fewer entries than the count of elements claimed by the dictionary.
        // DCHECK_LE(array_size, dictionary->NumberOfElements());
        let cmp = EnumIndexComparator::new(raw_dictionary);
        // Use AtomicSlot wrapper to ensure that std::sort uses atomic load and
        // store operations that are safe for concurrent marking.
        let start = AtomicSlot::from_compressed_object_slot(array.raw_field_of_first_element());
        sort_with_comp::<_, _, AtomicSlot, _, Shape, UnwrapIterImplFalse<AtomicSlot>>(
            start,
            start.add(array_size as u32),
            cmp,
        );
        FixedArray::right_trim_or_empty_direct_handle(isolate, array, array_size as u32)
    }
}

impl<IsolateT: Copy, Derived: Copy, Shape: Copy, const N: u32, const M: i32>
    test_code_stub_assembler::Make<IsolateT, Derived, N, M> for BaseNameDictionary<Derived, Shape>
where
    HashTable<Derived, Shape>: Make<IsolateT, Derived, N>,
{
    #[inline(always)]
    unsafe fn make(
        isolate: Ptr<IsolateT>,
        at_least_space_for: i32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle_2<Derived> {
        BaseNameDictionary::<Derived, Shape>::make::<IsolateT, N, M>(
            isolate,
            at_least_space_for,
            allocation,
            capacity_option,
        )
    }
}

impl NameDictionary {
    /// Creates a new NameDictionary.
    pub unsafe fn make<IsolateT: Copy, const N: u32>(
        isolate: Ptr<IsolateT>,
        at_least_space_for: i32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle_2<Self>
    where
        HashTable<Self, NameDictionaryShape>: Make<IsolateT, Self, N>,
    {
        let dict = BaseNameDictionary::<Self, NameDictionaryShape>::make::<
            IsolateT,
            N,
            { BaseNameDictionary::<Self, NameDictionaryShape>::OBJECT_HASH_INDEX },
        >(isolate, at_least_space_for, allocation, capacity_option);
        dict.set_flags(NameDictionaryFlags::new(Self::FLAGS_DEFAULT as u32));
        dict
    }
}

impl<IsolateT: Copy, const N: u32> test_code_stub_assembler::Make<IsolateT, NameDictionary, N, 0> for NameDictionary
where
    HashTable<Self, NameDictionaryShape>: Make<IsolateT, Self, N>,
{
    #[inline(always)]
    unsafe fn make(
        isolate: Ptr<IsolateT>,
        at_least_space_for: i32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle_2<NameDictionary> {
        NameDictionary::make::<IsolateT, N>(isolate, at_least_space_for, allocation, capacity_option)
    }
}

impl Dictionary<GlobalDictionary, GlobalDictionaryShape> {
    /// Delete a property from the dictionary.
    pub unsafe fn delete_entry_global_dictionary_shape_direct_handle(
        isolate: Ptr<Isolate>,
        dictionary: DirectHandle<GlobalDictionary>,
        entry: InternalIndex,
    ) -> DirectHandle<GlobalDictionary> {
        // DCHECK(TodoShape::ENTRY_SIZE != 3 || dictionary->DetailsAt(entry).is_configurable());
        dictionary.clear_entry(entry);
        dictionary.element_removed();
        Self::shrink(isolate, dictionary)
    }

    pub unsafe fn delete_entry_global_dictionary_shape_handle(
        isolate: Ptr<Isolate>,
        dictionary: Handle_2<GlobalDictionary>,
        entry: InternalIndex,
    ) -> Handle_2<GlobalDictionary> {
        // DCHECK(TodoShape::ENTRY_SIZE != 3 || dictionary->DetailsAt(entry).is_configurable());
        dictionary.clear_entry(entry);
        dictionary.element_removed();
        Self::shrink(isolate, dictionary)
    }

    pub unsafe fn unchecked_at_put_global_dictionary(
        isolate: Ptr<Isolate>,
        dictionary: DirectHandle<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
    ) {
        let entry = dictionary.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }, { GlobalDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, GlobalDictionaryShape, BaseNameDictionaryShape>(isolate, key);
        // If the entry is present set the value;
        if entry.is_not_found() {
            Self::unchecked_add_global_dictionary(isolate, dictionary, key, value, details);
        } else {
            // We don't need to copy over the enumeration index.
            dictionary.value_at_put(entry, value.deref_object());
            if GlobalDictionaryShape::ENTRY_SIZE == 3 {
                dictionary.details_at_put::<GlobalDictionaryShape, (), 0, 0, 0>(entry, details);
            }
        }
    }

    /// This method is only safe to use when it is guaranteed that the dictionary
    /// doesn't need to grow.
    /// The number of elements stored is not updated. Use
    /// |set_initial_number_of_elements| to update the number in one go.
    pub unsafe fn unchecked_add_global_dictionary_shape(
        isolate: Ptr<Isolate>,
        dictionary: Handle_2<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
    ) {
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let hash = BaseNameDictionaryShape::hash(roots, key);
        // Validate that the key is absent and we capacity is sufficient.
        // DCHECK(dictionary->has_sufficient_capacity_to_add(1));
        // Compute the key object.
        let k = BaseNameDictionaryShape::as_handle(isolate, key);
        let entry = dictionary.find_insertion_entry_read_only_roots::<{ HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }>(roots, hash);
        dictionary.set_entry(entry, k.deref_object(), value.deref_object(), details);
        // DCHECK(IsNumber(dictionary->KeyAt(entry)) || is_unique_name(TodoShape::Unwrap(dictionary->KeyAt(entry))));
    }

    pub unsafe fn shallow_copy(
        isolate: Ptr<Isolate>,
        dictionary: DirectHandle<GlobalDictionary>,
        allocation: AllocationType,
    ) -> Handle_2<GlobalDictionary> {
        cast::<GlobalDictionary, FixedArray, _, _>(isolate.factory().copy_fixed_array_with_map(
            <DirectHandle<FixedArray>>::from_direct_handle_global_dictionary(dictionary),
            GlobalDictionary::get_map(isolate.roots_table()),
            allocation,
        ))
    }

    /// Returns the key (slow).
    /// Backwards lookup (slow).
    pub unsafe fn slow_reverse_lookup_global_dictionary(&self, value: TaggedObject) -> TaggedObject {
        let dictionary = cast_ptr::<GlobalDictionary, _, Tagged<Dictionary<GlobalDictionary, GlobalDictionaryShape>>>(
            self.p(),
            SourceLocation::current_if_debug(),
        );
        let roots = get_read_only_roots();
        let range = dictionary.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let mut k = TaggedObject::new();
                if !dictionary.to_key_read_only_roots::<{ HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }, GlobalDictionaryShape>(roots, i, k.p()) {
                    break 'next;
                }
                let e = dictionary.value_at(i);
                if e.eq(value.base) {
                    return k;
                }
            }
            begin.inc();
        }
        TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base)
    }
}

impl<Derived: Copy, Shape: Copy> Dictionary<Derived, Shape> {
    pub unsafe fn delete_entry<
        const N: i32,
        const M: i32,
        const K: i32,
        const L: bool,
        T: Copy,
        U: Copy,
        const N2: i32,
        const N2_2: i32,
        const N2_3: i32,
    >(
        isolate: Ptr<Isolate>,
        dictionary: DirectHandle<Derived>,
        entry: InternalIndex,
    ) -> DirectHandle<Derived>
    where
        T: DetailsAtPut<Derived, U, N2, N2_2, N2_3>,
        HashTable<Derived, Shape>: Make<Isolate, Derived, 0> + Rehash<Derived>,
    {
        // DCHECK(TodoShape::ENTRY_SIZE != 3 || dictionary->DetailsAt(entry).is_configurable());
        dictionary.arrow().arrow().arrow().cast::<Self>().clear_entry::<N, M, K, L, T, U, N2, N2_2, N2_3>(entry);
        dictionary.arrow().arrow().arrow().cast::<HashTableBase>().element_removed();
        Self::shrink(isolate, dictionary)
    }

    pub unsafe fn delete_entry_handle<
        const N: i32,
        const M: i32,
        const K: i32,
        const L: bool,
        T: Copy,
        U: Copy,
        const N2: i32,
        const N2_2: i32,
        const N2_3: i32,
    >(
        isolate: Ptr<Isolate>,
        dictionary: Handle_2<Derived>,
        entry: InternalIndex,
    ) -> Handle_2<Derived>
    where
        T: DetailsAtPut<Derived, U, N2, N2_2, N2_3>,
        HashTable<Derived, Shape>: Make<Isolate, Derived, 0> + Rehash<Derived>,
    {
        // DCHECK(TodoShape::ENTRY_SIZE != 3 || dictionary->DetailsAt(entry).is_configurable());
        dictionary.arrow().arrow().cast::<Self>().clear_entry::<N, M, K, L, T, U, N2, N2_2, N2_3>(entry);
        dictionary.arrow().arrow().cast::<HashTableBase>().element_removed();
        Self::shrink(isolate, dictionary)
    }

    /// Generic at put operation.
    pub unsafe fn at_put<
        T: Copy,
        const N: i32,
        const M: i32,
        const K: bool,
        U: Copy,
        const L: i32,
        const N2: bool,
        V: Copy,
        W: Copy,
        const N2_2: i32,
        const N2_3: i32,
        const N2_4: i32,
        const N2_5: i32,
    >(
        isolate: Ptr<Isolate>,
        dictionary: Handle_2<Derived>,
        key: T,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
    ) -> Handle_2<Derived>
    where
        HashTable<Derived, Shape>: FirstProbe + Make<Isolate, Derived, 0> + Rehash<Derived>,
        U: IsMatch<T> + Hash<T> + AsHandle<Isolate, T>,
        V: DetailsAtPut<Derived, W, N2_2, N2_3, N2_4>,
    {
        let entry = dictionary
            .arrow()
            .arrow()
            .cast::<HashTable<Derived, Shape>>()
            .find_entry::<Isolate, T, N, M, K, U, U>(isolate, key);
        // If the entry is present set the value;
        if entry.is_not_found() {
            return Self::add::<Isolate, T, U, 0, N, M, L, N2, V, W, N2_2, N2_3, N2_4>(
                isolate,
                dictionary,
                key,
                value,
                details,
                Ptr::null(),
            );
        }
        // We don't need to copy over the enumeration index.
        dictionary.arrow().arrow().cast::<Self>().value_at_put::<N, M, L>(
            entry,
            value.deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if N2_5 == 3 {
            dictionary.arrow().arrow().cast::<Self>().details_at_put::<V, W, N2_2, N2_3, N2_4>(entry, details);
        }
        dictionary
    }

    pub unsafe fn unchecked_at_put<
        T: Copy,
        const N: i32,
        const M: i32,
        const K: bool,
        U: Copy,
        const L: i32,
        const N2: bool,
        V: Copy,
        W: Copy,
        const N2_2: i32,
        const N2_3: i32,
        const N2_4: i32,
        const N2_5: i32,
    >(
        isolate: Ptr<Isolate>,
        dictionary: DirectHandle<Derived>,
        key: T,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
    ) where
        HashTable<Derived, Shape>: FirstProbe,
        U: IsMatch<T> + Hash<T> + AsHandle<Isolate, T>,
        V: DetailsAtPut<Derived, W, N2_2, N2_3, N2_4>,
    {
        let entry = dictionary
            .arrow()
            .arrow()
            .arrow()
            .cast::<HashTable<Derived, Shape>>()
            .find_entry::<Isolate, T, N, M, K, U, U>(isolate, key);
        // If the entry is present set the value;
        if entry.is_not_found() {
            Self::unchecked_add::<Isolate, T, U, N, M, L, N2, V, W, N2_2, N2_3, N2_4>(
                isolate, dictionary, key, value, details,
            );
        } else {
            // We don't need to copy over the enumeration index.
            dictionary.arrow().arrow().arrow().cast::<Self>().value_at_put::<N, M, L>(
                entry,
                value.deref_object(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            if N2_5 == 3 {
                dictionary
                    .arrow()
                    .arrow()
                    .arrow()
                    .cast::<Self>()
                    .details_at_put::<V, W, N2_2, N2_3, N2_4>(entry, details);
            }
        }
    }

    pub unsafe fn add_direct_handle<
        IsolateT: Copy,
        T: Copy,
        U: Copy,
        const N: u32,
        const M: i32,
        const K: i32,
        const L: i32,
        const N2: bool,
        V: Copy,
        W: Copy,
        const N2_2: i32,
        const N2_3: i32,
        const N2_4: i32,
    >(
        isolate: Ptr<IsolateT>,
        mut dictionary: DirectHandle<Derived>,
        key: T,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> DirectHandle<Derived>
    where
        ReadOnlyRoots: New<IsolateT>,
        U: Hash<T> + AsHandle<IsolateT, T>,
        HashTable<Derived, Shape>: Make<IsolateT, Derived, N> + Rehash<Derived> + FirstProbe,
        V: DetailsAtPut<Derived, W, N2_2, N2_3, N2_4>,
    {
        let roots = <ReadOnlyRoots as New<IsolateT>>::new(isolate);
        let hash = <U as Hash<T>>::hash(roots, key);
        // Validate that the key is absent.
        // Check whether the dictionary should be extended.
        dictionary = HashTable::<Derived, Shape>::ensure_capacity_direct_handle::<IsolateT, N>(
            isolate,
            dictionary,
            1,
            AllocationType::Young,
        );
        // Compute the key object.
        let k = <U as AsHandle<IsolateT, T>>::as_handle(isolate, key);
        let entry = dictionary
            .arrow()
            .arrow()
            .arrow()
            .cast::<HashTable<Derived, Shape>>()
            .find_insertion_entry_read_only_roots::<M, K>(roots, hash);
        dictionary.arrow().arrow().arrow().cast::<Self>().set_entry::<M, K, L, N2, V, W, N2_2, N2_3, N2_4>(
            entry,
            k.deref_object(),
            value.deref_object(),
            details,
        );
        // DCHECK(IsNumber(dictionary->KeyAt(entry)) || is_unique_name(TodoShape::Unwrap(dictionary->KeyAt(entry))));
        dictionary.arrow().arrow().arrow().cast::<HashTableBase>().element_added();
        if !entry_out.is_null() {
            *entry_out.m() = entry;
        }
        dictionary
    }

    pub unsafe fn add<
        IsolateT: Copy,
        T: Copy,
        U: Copy,
        const N: u32,
        const M: i32,
        const K: i32,
        const L: i32,
        const N2: bool,
        V: Copy,
        W: Copy,
        const N2_2: i32,
        const N2_3: i32,
        const N2_4: i32,
    >(
        isolate: Ptr<IsolateT>,
        mut dictionary: Handle_2<Derived>,
        key: T,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> Handle_2<Derived>
    where
        ReadOnlyRoots: New<IsolateT>,
        U: Hash<T> + AsHandle<IsolateT, T>,
        HashTable<Derived, Shape>: Make<IsolateT, Derived, N> + Rehash<Derived> + FirstProbe,
        V: DetailsAtPut<Derived, W, N2_2, N2_3, N2_4>,
    {
        let roots = <ReadOnlyRoots as New<IsolateT>>::new(isolate);
        let hash = <U as Hash<T>>::hash(roots, key);
        // Validate that the key is absent.
        // Check whether the dictionary should be extended.
        dictionary =
            HashTable::<Derived, Shape>::ensure_capacity::<IsolateT, N>(isolate, dictionary, 1, AllocationType::Young);
        // Compute the key object.
        let k = <U as AsHandle<IsolateT, T>>::as_handle(isolate, key);
        let entry = dictionary
            .arrow()
            .arrow()
            .cast::<HashTable<Derived, Shape>>()
            .find_insertion_entry_read_only_roots::<M, K>(roots, hash);
        dictionary.arrow().arrow().cast::<Self>().set_entry::<M, K, L, N2, V, W, N2_2, N2_3, N2_4>(
            entry,
            k.deref_object(),
            value.deref_object(),
            details,
        );
        // DCHECK(IsNumber(dictionary->KeyAt(entry)) || is_unique_name(TodoShape::Unwrap(dictionary->KeyAt(entry))));
        dictionary.arrow().arrow().cast::<HashTableBase>().element_added();
        if !entry_out.is_null() {
            *entry_out.m() = entry;
        }
        dictionary
    }

    pub unsafe fn unchecked_add<
        IsolateT: Copy,
        T: Copy,
        U: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: bool,
        V: Copy,
        W: Copy,
        const N2: i32,
        const N2_2: i32,
        const N2_3: i32,
    >(
        isolate: Ptr<IsolateT>,
        dictionary: DirectHandle<Derived>,
        key: T,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
    ) where
        ReadOnlyRoots: New<IsolateT>,
        U: Hash<T> + AsHandle<IsolateT, T>,
        HashTable<Derived, Shape>: FirstProbe,
        V: DetailsAtPut<Derived, W, N2, N2_2, N2_3>,
    {
        let roots = <ReadOnlyRoots as New<IsolateT>>::new(isolate);
        let hash = <U as Hash<T>>::hash(roots, key);
        // Validate that the key is absent and we capacity is sufficient.
        // DCHECK(dictionary->has_sufficient_capacity_to_add(1));
        // Compute the key object.
        let k = <U as AsHandle<IsolateT, T>>::as_handle(isolate, key);
        let entry = dictionary
            .arrow()
            .arrow()
            .arrow()
            .cast::<HashTable<Derived, Shape>>()
            .find_insertion_entry_read_only_roots::<N, M>(roots, hash);
        dictionary.arrow().arrow().arrow().cast::<Self>().set_entry::<N, M, K, L, V, W, N2, N2_2, N2_3>(
            entry,
            k.deref_object(),
            value.deref_object(),
            details,
        );
        // DCHECK(IsNumber(dictionary->KeyAt(entry)) || is_unique_name(TodoShape::Unwrap(dictionary->KeyAt(entry))));
    }

    pub unsafe fn unchecked_add_handle<
        T: Copy,
        U: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: bool,
        V: Copy,
        W: Copy,
        const N2: i32,
        const N2_2: i32,
        const N2_3: i32,
    >(
        isolate: Ptr<Isolate>,
        dictionary: Handle_2<Derived>,
        key: T,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
    ) where
        U: Hash<T> + AsHandle<Isolate, T>,
        HashTable<Derived, Shape>: FirstProbe,
        V: DetailsAtPut<Derived, W, N2, N2_2, N2_3>,
    {
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let hash = <U as Hash<T>>::hash(roots, key);
        // Validate that the key is absent and we capacity is sufficient.
        // DCHECK(dictionary->has_sufficient_capacity_to_add(1));
        // Compute the key object.
        let k = <U as AsHandle<Isolate, T>>::as_handle(isolate, key);
        let entry = dictionary
            .arrow()
            .arrow()
            .cast::<HashTable<Derived, Shape>>()
            .find_insertion_entry_read_only_roots::<N, M>(roots, hash);
        dictionary.arrow().arrow().cast::<Self>().set_entry::<N, M, K, L, V, W, N2, N2_2, N2_3>(
            entry,
            k.deref_object(),
            value.deref_object(),
            details,
        );
        // DCHECK(IsNumber(dictionary->KeyAt(entry)) || is_unique_name(TodoShape::Unwrap(dictionary->KeyAt(entry))));
    }

    pub unsafe fn number_of_enumerable_properties<const N: i32, const M: i32, T: Copy>(&self) -> i32
    where
        T: Unwrap,
        Self: DetailsAt,
    {
        let roots = get_read_only_roots();
        let mut result: i32 = 0;
        let range = self.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let mut k = TaggedObject::new();
                if !self.to_key_read_only_roots::<N, M, T>(roots, i, k.p()) {
                    break 'next;
                }
                if Object::filter_key(k, ENUMERABLE_STRINGS) {
                    break 'next;
                }
                let details = <Self as DetailsAt>::details_at(self, i);
                let attr = details.attributes();
                if (attr & ONLY_ENUMERABLE) == 0 {
                    result = result.wrapping_add(1);
                }
            }
            begin.inc();
        }
        result
    }

    pub unsafe fn slow_reverse_lookup<const N: i32, const M: i32, T: Copy>(&self, value: TaggedObject) -> TaggedObject
    where
        Self: ValueAt,
    {
        let dictionary =
            cast_ptr::<Derived, _, Tagged<Dictionary<Derived, Shape>>>(self.p(), SourceLocation::current_if_debug());
        let roots = get_read_only_roots();
        let range = dictionary.arrow().cast::<HashTableBase>().iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let mut k = TaggedObject::new();
                if !dictionary.arrow().cast::<HashTable<Derived, Shape>>().to_key_read_only_roots::<N, M, BaseShape<T>>(
                    roots,
                    i,
                    k.p(),
                ) {
                    break 'next;
                }
                let e = <Self as ValueAt>::value_at(&dictionary.arrow().cast::<Self>(), i);
                if e.eq(value.base) {
                    return k;
                }
            }
            begin.inc();
        }
        TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base)
    }
}

impl Dictionary<NumberDictionary, NumberDictionaryShape> {
    pub unsafe fn at_put_direct_handle(
        isolate: Ptr<Isolate>,
        dictionary: DirectHandle<NumberDictionary>,
        key: u32,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
    ) -> DirectHandle<NumberDictionary> {
        let entry = dictionary.find_entry::<Isolate, u32, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK }, NumberDictionaryBaseShape, NumberDictionaryBaseShape>(isolate, key);
        // If the entry is present set the value;
        if entry.is_not_found() {
            return Self::add_direct_handle::<
                _,
                _,
                NumberDictionaryBaseShape,
                0,
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                { NumberDictionary::ENTRY_VALUE_INDEX },
                { HAS_DETAILS },
                BaseDictionaryShape<u32>,
                NumberDictionaryShape,
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                { NumberDictionary::ENTRY_DETAILS_INDEX },
            >(isolate, dictionary, key, value, details, Ptr::null());
        }
        // We don't need to copy over the enumeration index.
        dictionary.value_at_put::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_VALUE_INDEX }>(entry, value.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        if NumberDictionaryShape::ENTRY_SIZE == 3 {
            dictionary.details_at_put::<BaseDictionaryShape<u32>, NumberDictionaryShape, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
        }
        dictionary
    }

    pub unsafe fn shallow_copy(
        isolate: Ptr<Isolate>,
        dictionary: DirectHandle<NumberDictionary>,
        allocation: AllocationType,
    ) -> Handle_2<NumberDictionary> {
        cast::<NumberDictionary, FixedArray, _, _>(isolate.factory().copy_fixed_array_with_map(
            DirectHandle::from_direct_handle_number_dictionary(dictionary),
            NumberDictionary::get_map(isolate.roots_table()),
            allocation,
        ))
    }
}

pub trait Add<IsolateT, T, U, const N: u32>: Sized {
    unsafe fn add(
        isolate: Ptr<IsolateT>,
        dictionary: T,
        key: U,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> T;
}

pub trait AsHandle<T, U>: Sized {
    unsafe fn as_handle(isolate: Ptr<T>, key: U) -> DirectHandle<Object, Handle<Object>>;
}

impl Dictionary<GlobalDictionary, GlobalDictionaryShape> {
    pub unsafe fn add_global_dictionary_direct_handle<IsolateT: Copy, const N: u32>(
        isolate: Ptr<IsolateT>,
        mut dictionary: DirectHandle<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> DirectHandle<GlobalDictionary>
    where
        ReadOnlyRoots: New<IsolateT>,
        HashTable<GlobalDictionary, GlobalDictionaryShape>: Make<IsolateT, GlobalDictionary, N>,
        BaseNameDictionaryShape: AsHandle<IsolateT, DirectHandle<Name>>,
    {
        let roots = <ReadOnlyRoots as New<IsolateT>>::new(isolate);
        let hash = BaseNameDictionaryShape::hash(roots, key);
        // Validate that the key is absent.
        // Check whether the dictionary should be extended.
        dictionary = HashTable::<GlobalDictionary, GlobalDictionaryShape>::ensure_capacity_direct_handle::<IsolateT, N>(
            isolate,
            dictionary,
            1,
            AllocationType::Young,
        );
        // Compute the key object.
        let k = <BaseNameDictionaryShape as AsHandle<IsolateT, DirectHandle<Name>>>::as_handle(isolate, key);
        let entry = dictionary.find_insertion_entry_read_only_roots::<{ HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }>(roots, hash);
        dictionary.set_entry(entry, k.deref_object(), value.deref_object(), details);
        // DCHECK(IsNumber(dictionary->KeyAt(entry)) || is_unique_name(TodoShape::Unwrap(dictionary->KeyAt(entry))));
        dictionary.element_added();
        if !entry_out.is_null() {
            *entry_out.m() = entry;
        }
        dictionary
    }

    pub unsafe fn add_global_dictionary_handle<IsolateT: Copy, const N: u32>(
        isolate: Ptr<IsolateT>,
        mut dictionary: Handle_2<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> Handle_2<GlobalDictionary>
    where
        ReadOnlyRoots: New<IsolateT>,
        HashTable<GlobalDictionary, GlobalDictionaryShape>: Make<IsolateT, GlobalDictionary, N>,
        BaseNameDictionaryShape: AsHandle<IsolateT, DirectHandle<Name>>,
    {
        let roots = <ReadOnlyRoots as New<IsolateT>>::new(isolate);
        let hash = BaseNameDictionaryShape::hash(roots, key);
        // Validate that the key is absent.
        // Check whether the dictionary should be extended.
        dictionary = HashTable::<GlobalDictionary, GlobalDictionaryShape>::ensure_capacity::<IsolateT, N>(
            isolate,
            dictionary,
            1,
            AllocationType::Young,
        );
        // Compute the key object.
        let k = <BaseNameDictionaryShape as AsHandle<IsolateT, DirectHandle<Name>>>::as_handle(isolate, key);
        let entry = dictionary.find_insertion_entry_read_only_roots::<{ HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }>(roots, hash);
        dictionary.set_entry(entry, k.deref_object(), value.deref_object(), details);
        // DCHECK(IsNumber(dictionary->KeyAt(entry)) || is_unique_name(TodoShape::Unwrap(dictionary->KeyAt(entry))));
        dictionary.element_added();
        if !entry_out.is_null() {
            *entry_out.m() = entry;
        }
        dictionary
    }

    pub unsafe fn unchecked_add_global_dictionary<IsolateT: Copy>(
        isolate: Ptr<IsolateT>,
        dictionary: DirectHandle<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
    ) where
        ReadOnlyRoots: New<IsolateT>,
        BaseNameDictionaryShape: AsHandle<IsolateT, DirectHandle<Name>>,
    {
        let roots = <ReadOnlyRoots as New<IsolateT>>::new(isolate);
        let hash = BaseNameDictionaryShape::hash(roots, key);
        // Validate that the key is absent and we capacity is sufficient.
        // DCHECK(dictionary->has_sufficient_capacity_to_add(1));
        // Compute the key object.
        let k = <BaseNameDictionaryShape as AsHandle<IsolateT, DirectHandle<Name>>>::as_handle(isolate, key);
        let entry = dictionary.find_insertion_entry_read_only_roots::<{ HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }>(roots, hash);
        dictionary.set_entry(entry, k.deref_object(), value.deref_object(), details);
        // DCHECK(IsNumber(dictionary->KeyAt(entry)) || is_unique_name(TodoShape::Unwrap(dictionary->KeyAt(entry))));
    }
}

impl<IsolateT: Copy, const N: u32> Add<IsolateT, DirectHandle<GlobalDictionary>, DirectHandle<Name>, N>
    for Dictionary<GlobalDictionary, GlobalDictionaryShape>
where
    ReadOnlyRoots: New<IsolateT>,
    HashTable<GlobalDictionary, GlobalDictionaryShape>: Make<IsolateT, GlobalDictionary, N>,
    BaseNameDictionaryShape: AsHandle<IsolateT, DirectHandle<Name>>,
{
    #[inline(always)]
    unsafe fn add(
        isolate: Ptr<IsolateT>,
        dictionary: DirectHandle<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> DirectHandle<GlobalDictionary> {
        Dictionary::<GlobalDictionary, GlobalDictionaryShape>::add_global_dictionary_direct_handle::<IsolateT, N>(
            isolate, dictionary, key, value, details, entry_out,
        )
    }
}

impl<IsolateT: Copy, const N: u32> Add<IsolateT, Handle_2<GlobalDictionary>, DirectHandle<Name>, N>
    for Dictionary<GlobalDictionary, GlobalDictionaryShape>
where
    ReadOnlyRoots: New<IsolateT>,
    HashTable<GlobalDictionary, GlobalDictionaryShape>: Make<IsolateT, GlobalDictionary, N>,
    BaseNameDictionaryShape: AsHandle<IsolateT, DirectHandle<Name>>,
{
    #[inline(always)]
    unsafe fn add(
        isolate: Ptr<IsolateT>,
        dictionary: Handle_2<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> Handle_2<GlobalDictionary> {
        Dictionary::<GlobalDictionary, GlobalDictionaryShape>::add_global_dictionary_handle::<IsolateT, N>(
            isolate, dictionary, key, value, details, entry_out,
        )
    }
}

impl<T: Copy, const N: u32> Add<T, DirectHandle<NameDictionary>, DirectHandle<Name>, N>
    for Dictionary<NameDictionary, NameDictionaryShape>
where
    ReadOnlyRoots: New<T>,
    HashTable<NameDictionary, NameDictionaryShape>: Make<T, NameDictionary, N>,
    BaseNameDictionaryShape: AsHandle<T, DirectHandle<Name>>,
{
    #[inline(always)]
    unsafe fn add(
        isolate: Ptr<T>,
        dictionary: DirectHandle<NameDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> DirectHandle<NameDictionary> {
        Dictionary::<NameDictionary, NameDictionaryShape>::add_direct_handle::<
            T,
            DirectHandle<Name>,
            BaseNameDictionaryShape,
            N,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_VALUE_INDEX },
            { HAS_DETAILS },
            BaseDictionaryShape<DirectHandle<Name>>,
            NameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_DETAILS_INDEX },
        >(isolate, dictionary, key, value, details, entry_out)
    }
}

impl<T: Copy, const N: u32> Add<T, DirectHandle<NumberDictionary>, u32, N>
    for Dictionary<NumberDictionary, NumberDictionaryShape>
where
    ReadOnlyRoots: New<T>,
    HashTable<NumberDictionary, NumberDictionaryShape>: Make<T, NumberDictionary, N>,
    NumberDictionaryBaseShape: AsHandle<T, u32>,
{
    #[inline(always)]
    unsafe fn add(
        isolate: Ptr<T>,
        dictionary: DirectHandle<NumberDictionary>,
        key: u32,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> DirectHandle<NumberDictionary> {
        Dictionary::<NumberDictionary, NumberDictionaryShape>::add_direct_handle::<
            T,
            u32,
            NumberDictionaryBaseShape,
            N,
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { NumberDictionary::ENTRY_VALUE_INDEX },
            { HAS_DETAILS },
            BaseDictionaryShape<u32>,
            NumberDictionaryShape,
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { NumberDictionary::ENTRY_DETAILS_INDEX },
        >(isolate, dictionary, key, value, details, entry_out)
    }
}

impl<T: Copy, const N: u32> Add<T, DirectHandle<SimpleNameDictionary>, DirectHandle<Name>, N>
    for Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape>
where
    ReadOnlyRoots: New<T>,
    HashTable<SimpleNameDictionary, SimpleNameDictionaryShape>: Make<T, SimpleNameDictionary, N>,
    BaseNameDictionaryShape: AsHandle<T, DirectHandle<Name>>,
{
    #[inline(always)]
    unsafe fn add(
        isolate: Ptr<T>,
        dictionary: DirectHandle<SimpleNameDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> DirectHandle<SimpleNameDictionary> {
        Dictionary::<SimpleNameDictionary, SimpleNameDictionaryShape>::add_direct_handle::<
            T,
            DirectHandle<Name>,
            BaseNameDictionaryShape,
            N,
            { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ELEMENTS_START_INDEX },
            { SimpleNameDictionary::ENTRY_VALUE_INDEX },
            { SimpleNameDictionaryShape::HAS_DETAILS },
            SimpleNameDictionaryShape,
            (),
            0,
            0,
            0,
        >(isolate, dictionary, key, value, details, entry_out)
    }
}

impl<T: Copy, const N: u32> Add<T, DirectHandle<SimpleNumberDictionary>, u32, N>
    for Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>
where
    ReadOnlyRoots: New<T>,
    HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape>: Make<T, SimpleNumberDictionary, N>,
    NumberDictionaryBaseShape: AsHandle<T, u32>,
{
    #[inline(always)]
    unsafe fn add(
        isolate: Ptr<T>,
        dictionary: DirectHandle<SimpleNumberDictionary>,
        key: u32,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> DirectHandle<SimpleNumberDictionary> {
        Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::add_direct_handle::<
            T,
            u32,
            NumberDictionaryBaseShape,
            N,
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX },
            { SimpleNumberDictionary::ENTRY_VALUE_INDEX },
            { SimpleNumberDictionaryShape::HAS_DETAILS },
            SimpleNumberDictionaryShape,
            (),
            0,
            0,
            0,
        >(isolate, dictionary, key, value, details, entry_out)
    }
}

impl<T: Copy, const N: u32> Add<T, Handle_2<NameDictionary>, DirectHandle<Name>, N>
    for Dictionary<NameDictionary, NameDictionaryShape>
where
    ReadOnlyRoots: New<T>,
    HashTable<NameDictionary, NameDictionaryShape>: Make<T, NameDictionary, N>,
    BaseNameDictionaryShape: AsHandle<T, DirectHandle<Name>>,
{
    #[inline(always)]
    unsafe fn add(
        isolate: Ptr<T>,
        dictionary: Handle_2<NameDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> Handle_2<NameDictionary> {
        Dictionary::<NameDictionary, NameDictionaryShape>::add::<
            T,
            DirectHandle<Name>,
            BaseNameDictionaryShape,
            N,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_VALUE_INDEX },
            { HAS_DETAILS },
            BaseDictionaryShape<DirectHandle<Name>>,
            NameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_DETAILS_INDEX },
        >(isolate, dictionary, key, value, details, entry_out)
    }
}

impl<T: Copy, const N: u32> Add<T, Handle_2<NumberDictionary>, u32, N>
    for Dictionary<NumberDictionary, NumberDictionaryShape>
where
    ReadOnlyRoots: New<T>,
    HashTable<NumberDictionary, NumberDictionaryShape>: Make<T, NumberDictionary, N>,
    NumberDictionaryBaseShape: AsHandle<T, u32>,
{
    #[inline(always)]
    unsafe fn add(
        isolate: Ptr<T>,
        dictionary: Handle_2<NumberDictionary>,
        key: u32,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> Handle_2<NumberDictionary> {
        Dictionary::<NumberDictionary, NumberDictionaryShape>::add::<
            T,
            u32,
            NumberDictionaryBaseShape,
            N,
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { NumberDictionary::ENTRY_VALUE_INDEX },
            { HAS_DETAILS },
            BaseDictionaryShape<u32>,
            NumberDictionaryShape,
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { NumberDictionary::ENTRY_DETAILS_INDEX },
        >(isolate, dictionary, key, value, details, entry_out)
    }
}

impl<T: Copy, const N: u32> Add<T, Handle_2<SimpleNameDictionary>, DirectHandle<Name>, N>
    for Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape>
where
    ReadOnlyRoots: New<T>,
    HashTable<SimpleNameDictionary, SimpleNameDictionaryShape>: Make<T, SimpleNameDictionary, N>,
    BaseNameDictionaryShape: AsHandle<T, DirectHandle<Name>>,
{
    #[inline(always)]
    unsafe fn add(
        isolate: Ptr<T>,
        dictionary: Handle_2<SimpleNameDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> Handle_2<SimpleNameDictionary> {
        Dictionary::<SimpleNameDictionary, SimpleNameDictionaryShape>::add::<
            T,
            DirectHandle<Name>,
            BaseNameDictionaryShape,
            N,
            { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ELEMENTS_START_INDEX },
            { SimpleNameDictionary::ENTRY_VALUE_INDEX },
            { SimpleNameDictionaryShape::HAS_DETAILS },
            SimpleNameDictionaryShape,
            (),
            0,
            0,
            0,
        >(isolate, dictionary, key, value, details, entry_out)
    }
}

impl<T: Copy, const N: u32> Add<T, Handle_2<SimpleNumberDictionary>, u32, N>
    for Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>
where
    ReadOnlyRoots: New<T>,
    HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape>: Make<T, SimpleNumberDictionary, N>,
    NumberDictionaryBaseShape: AsHandle<T, u32>,
{
    #[inline(always)]
    unsafe fn add(
        isolate: Ptr<T>,
        dictionary: Handle_2<SimpleNumberDictionary>,
        key: u32,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> Handle_2<SimpleNumberDictionary> {
        Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::add::<
            T,
            u32,
            NumberDictionaryBaseShape,
            N,
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX },
            { SimpleNumberDictionary::ENTRY_VALUE_INDEX },
            { SimpleNumberDictionaryShape::HAS_DETAILS },
            SimpleNumberDictionaryShape,
            (),
            0,
            0,
            0,
        >(isolate, dictionary, key, value, details, entry_out)
    }
}

impl Dictionary<NameDictionary, NameDictionaryShape> {
    pub unsafe fn shallow_copy(
        isolate: Ptr<Isolate>,
        dictionary: DirectHandle<NameDictionary>,
        allocation: AllocationType,
    ) -> Handle_2<NameDictionary> {
        cast::<NameDictionary, FixedArray, _, _>(isolate.factory().copy_fixed_array_with_map(
            DirectHandle::from_direct_handle_name_dictionary(dictionary),
            NameDictionary::get_map(isolate.roots_table()),
            allocation,
        ))
    }
}

impl Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape> {
    pub unsafe fn shallow_copy(
        isolate: Ptr<Isolate>,
        dictionary: DirectHandle<SimpleNameDictionary>,
        allocation: AllocationType,
    ) -> Handle_2<SimpleNameDictionary> {
        cast::<SimpleNameDictionary, FixedArray, _, _>(isolate.factory().copy_fixed_array_with_map(
            <DirectHandle<FixedArray>>::from_direct_handle_simple_name_dictionary(dictionary),
            SimpleNameDictionary::get_map(isolate.roots_table()),
            allocation,
        ))
    }
}

impl Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape> {
    pub unsafe fn shallow_copy(
        isolate: Ptr<Isolate>,
        dictionary: DirectHandle<SimpleNumberDictionary>,
        allocation: AllocationType,
    ) -> Handle_2<SimpleNumberDictionary> {
        cast::<SimpleNumberDictionary, FixedArray, _, _>(isolate.factory().copy_fixed_array_with_map(
            <DirectHandle<FixedArray>>::from_direct_handle_simple_number_dictionary(dictionary),
            SimpleNumberDictionary::get_map(isolate.roots_table()),
            allocation,
        ))
    }
}

rt::forward!(Dictionary<NameDictionary, NameDictionaryShape> as ShallowCopy<NameDictionary>: shallow_copy(isolate: Ptr<Isolate>, dictionary: DirectHandle<NameDictionary>, allocation: AllocationType) -> Handle_2<NameDictionary> = Self::shallow_copy);
rt::forward!(Dictionary<NumberDictionary, NumberDictionaryShape> as ShallowCopy<NumberDictionary>: shallow_copy(isolate: Ptr<Isolate>, dictionary: DirectHandle<NumberDictionary>, allocation: AllocationType) -> Handle_2<NumberDictionary> = Self::shallow_copy);

impl SimpleNumberDictionary {
    pub unsafe fn set(
        isolate: Ptr<Isolate>,
        dictionary: Handle_2<Self>,
        key: u32,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<Self> {
        Dictionary::<Self, SimpleNumberDictionaryShape>::at_put::<
            _,
            { HashTable::<Self, SimpleNumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<Self, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX },
            { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
            NumberDictionaryBaseShape,
            { Self::ENTRY_VALUE_INDEX },
            { SimpleNumberDictionaryShape::HAS_DETAILS },
            SimpleNumberDictionaryShape,
            (),
            0,
            0,
            0,
            { SimpleNumberDictionaryShape::ENTRY_SIZE },
        >(isolate, dictionary, key, value, PropertyDetails::empty(PropertyCellType::NO_CELL))
    }
}

impl SimpleNameDictionary {
    pub unsafe fn set(
        isolate: Ptr<Isolate>,
        dictionary: Handle_2<Self>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<Self> {
        Dictionary::<Self, SimpleNameDictionaryShape>::at_put::<
            _,
            { HashTable::<Self, SimpleNameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<Self, SimpleNameDictionaryShape>::ELEMENTS_START_INDEX },
            { SimpleNameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
            BaseNameDictionaryShape,
            { Self::ENTRY_VALUE_INDEX },
            { SimpleNameDictionaryShape::HAS_DETAILS },
            SimpleNameDictionaryShape,
            (),
            0,
            0,
            0,
            { SimpleNameDictionaryShape::ENTRY_SIZE },
        >(isolate, dictionary, key, value, PropertyDetails::empty(PropertyCellType::NO_CELL))
    }
}

impl NumberDictionary {
    pub unsafe fn update_max_number_key(&self, key: u32, dictionary_holder: DirectHandle<JSObject>) {
        // If the dictionary requires slow elements an element has already
        // been added at a high index.
        if self.requires_slow_elements() {
            return;
        }
        // Check if this index is high enough that we should require slow
        // elements.
        if key > Self::REQUIRES_SLOW_ELEMENTS_LIMIT {
            if !dictionary_holder.is_null() {
                dictionary_holder.require_slow_elements(Tagged::from_ptr(self.p()));
            }
            self.set_requires_slow_elements();
            return;
        }
        // Update max key value.
        let max_index_object = self.get(Self::MAX_NUMBER_KEY_INDEX as u32);
        if !HeapObject::is_smi_object(max_index_object) || self.max_number_key() < key {
            <TaggedArrayBase<FixedArray, Object>>::set(
                self,
                Self::MAX_NUMBER_KEY_INDEX as u32,
                Smi::from_int((key << Self::REQUIRES_SLOW_ELEMENTS_TAG_SIZE) as i32),
            );
        }
    }

    /// Type specific at put (default NONE attributes is used when adding).
    pub unsafe fn set_direct_handle(
        isolate: Ptr<Isolate>,
        dictionary: DirectHandle<Self>,
        key: u32,
        value: DirectHandle<Object, Handle<Object>>,
        dictionary_holder: DirectHandle<JSObject>,
        details: PropertyDetails,
    ) -> DirectHandle<Self> {
        // We could call Set with empty dictionaries. update_max_number_key doesn't
        // expect empty dictionaries so make sure to call at_put that correctly handles
        // them by creating new dictionary when required.
        let new_dictionary =
            Dictionary::<Self, NumberDictionaryShape>::at_put_direct_handle(isolate, dictionary, key, value, details);
        new_dictionary.update_max_number_key(key, dictionary_holder);
        new_dictionary
    }

    pub unsafe fn set_handle(
        isolate: Ptr<Isolate>,
        dictionary: Handle_2<Self>,
        key: u32,
        value: DirectHandle<Object, Handle<Object>>,
        dictionary_holder: DirectHandle<JSObject>,
        details: PropertyDetails,
    ) -> Handle_2<Self> {
        // We could call Set with empty dictionaries. update_max_number_key doesn't
        // expect empty dictionaries so make sure to call at_put that correctly handles
        // them by creating new dictionary when required.
        let new_dictionary = Dictionary::<Self, NumberDictionaryShape>::at_put::<
            _,
            { HashTable::<Self, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<Self, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
            NumberDictionaryBaseShape,
            { Self::ENTRY_VALUE_INDEX },
            { HAS_DETAILS },
            BaseDictionaryShape<u32>,
            NumberDictionaryShape,
            { HashTable::<Self, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<Self, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { Self::ENTRY_DETAILS_INDEX },
            { NumberDictionaryShape::ENTRY_SIZE },
        >(isolate, dictionary, key, value, details);
        new_dictionary.update_max_number_key(key, dictionary_holder);
        new_dictionary
    }

    /// This method is only safe to use when it is guaranteed that the dictionary
    /// doesn't need to grow.
    /// The number of elements stored and the maximum index is not updated. Use
    /// |set_initial_number_of_elements| and |update_max_number_key| to update the number
    /// in one go.
    pub unsafe fn unchecked_set(
        isolate: Ptr<Isolate>,
        dictionary: DirectHandle<Self>,
        key: u32,
        value: DirectHandle<Object, Handle<Object>>,
    ) {
        Dictionary::<Self, NumberDictionaryShape>::unchecked_at_put::<
            _,
            { HashTable::<Self, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<Self, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
            NumberDictionaryBaseShape,
            { Self::ENTRY_VALUE_INDEX },
            { HAS_DETAILS },
            BaseDictionaryShape<u32>,
            NumberDictionaryShape,
            { HashTable::<Self, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<Self, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { Self::ENTRY_DETAILS_INDEX },
            { NumberDictionaryShape::ENTRY_SIZE },
        >(isolate, dictionary, key, value, PropertyDetails::empty(PropertyCellType::NO_CELL));
    }

    /// Sorting support
    pub unsafe fn copy_values_to(&self, elements: Tagged<FixedArray>) {
        let roots = get_read_only_roots();
        let mut pos: u32 = 0;
        let no_gc = DisallowGarbageCollection::new();
        rt::object!(WriteBarrierModeScope, mut mode = elements.get_write_barrier_mode(no_gc));
        let range = self.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let mut k = TaggedObject::new();
            if self.to_key_read_only_roots::<{ HashTable::<Self, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<Self, NumberDictionaryShape>::ELEMENTS_START_INDEX }, BaseShape<u32>>(roots, i, k.p()) {
                elements.set_value(pos, self.value_at(i), mode.deref());
                pos = pos.wrapping_add(1);
            }
            begin.inc();
        }
        // DCHECK_EQ(pos, elements->ulength().value());
    }
}

impl<Derived: Copy, Shape: Copy> ObjectHashTableBase<Derived, Shape> {
    /// Overwrite all keys and values with the hole value.
    pub unsafe fn fill_entries_with_holes(table: DirectHandle<Derived>) {
        let roots = get_read_only_roots();
        let length = *Ptr::to(&mut table.arrow().arrow().arrow().cast::<FixedArrayBase>().ulength()).value_move();
        let mut i = HashTable::<Derived, Shape>::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(
            InternalIndex::new(0),
        ) as u32;
        while i < length {
            table.arrow().arrow().arrow().cast::<FixedArray>().set_the_hole_read_only_roots(roots, i);
            i += 1;
        }
    }

    pub unsafe fn lookup_with_hash(&self, key: DirectHandle<Object, Handle<Object>>, hash: i32) -> TaggedObject
    where
        HashTable<Derived, Shape>: FirstProbe,
    {
        let roots = get_read_only_roots();
        // DCHECK(this->is_key(roots, *key));
        let entry = self.find_entry_read_only_roots::<DirectHandle<Object, Handle<Object>>, { ENTRY_SIZE }, { ELEMENTS_START_INDEX }, { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK }, ObjectHashTableShapeBase>(roots, key, hash);
        if entry.is_not_found() {
            return TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base);
        }
        self.get(
            HashTable::<Derived, Shape>::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(entry)
                .wrapping_add(1) as u32,
        )
    }

    /// Looks up the value associated with the given key. The hole value is
    /// returned in case the key is not present.
    pub unsafe fn lookup(&self, key: DirectHandle<Object, Handle<Object>>) -> TaggedObject
    where
        HashTable<Derived, Shape>: FirstProbe,
    {
        let roots = get_read_only_roots();
        // DCHECK(this->is_key(roots, *key));
        // If the object does not have an identity hash, it was never used as a key.
        let hash = Object::get_hash(key.deref_object());
        if is_undefined_object(hash) {
            return TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base);
        }
        self.lookup_with_hash(key, Smi::to_int(hash))
    }

    /// Returns the value at entry.
    pub unsafe fn value_at(&self, entry: InternalIndex) -> TaggedObject {
        self.get(Self::entry_to_value_index(entry) as u32)
    }

    /// Adds (or overwrites) the value associated with the given key.
    pub unsafe fn put(
        isolate: Ptr<Isolate>,
        table: Handle_2<Derived>,
        key: DirectHandle<Object, Handle<Object>>,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<Derived>
    where
        HashTable<Derived, Shape>: FirstProbe + Make<Isolate, Derived, 0> + Rehash<Derived>,
        Ptr<Isolate>: RehashObjectHashTableAndGcIfNeeded<Derived>,
        Self: AddEntry,
    {
        // DCHECK(table->is_key(ReadOnlyRoots(isolate), *key));
        // DCHECK(!is_the_hole(*value));
        // Make sure the key object has an identity hash code.
        let hash = Object::get_or_create_hash(key.deref_object(), isolate).value();
        Self::put_with_hash(isolate, table, key, value, hash)
    }

    pub unsafe fn put_with_hash(
        isolate: Ptr<Isolate>,
        mut table: Handle_2<Derived>,
        key: DirectHandle<Object, Handle<Object>>,
        value: DirectHandle<Object, Handle<Object>>,
        hash: i32,
    ) -> Handle_2<Derived>
    where
        HashTable<Derived, Shape>: FirstProbe + Make<Isolate, Derived, 0> + Rehash<Derived>,
        Ptr<Isolate>: RehashObjectHashTableAndGcIfNeeded<Derived>,
        Self: AddEntry,
    {
        let roots = ReadOnlyRoots::from_isolate(isolate);
        // DCHECK(table->is_key(roots, *key));
        // DCHECK(!is_the_hole(*value));
        let entry = table.arrow().arrow().cast::<HashTable<Derived, Shape>>().find_entry_read_only_roots::<DirectHandle<Object, Handle<Object>>, { ENTRY_SIZE }, { ELEMENTS_START_INDEX }, { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK }, ObjectHashTableShapeBase>(roots, key, hash);
        // Key is already in table, just overwrite value.
        if entry.is_found() {
            table.arrow().arrow().cast::<TaggedArrayBase<FixedArray, Object>>().set_value(
                Self::entry_to_value_index(entry) as u32,
                value.deref_object(),
                DEFAULT_MODE,
            );
            return table;
        }
        <Ptr<Isolate> as RehashObjectHashTableAndGcIfNeeded<Derived>>::rehash_object_hash_table_and_gc_if_needed(
            isolate, table,
        );
        // Check whether the hash table should be extended.
        table = HashTable::<Derived, Shape>::ensure_capacity::<Isolate, 0>(isolate, table, 1, AllocationType::Young);
        <Self as AddEntry>::add_entry(
            &table.arrow().arrow().cast::<Self>(),
            table
                .arrow()
                .arrow()
                .cast::<HashTable<Derived, Shape>>()
                .find_insertion_entry::<Isolate, { ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(isolate, hash as u32),
            key.deref_object(),
            value.deref_object(),
        );
        table
    }

    /// Returns an ObjectHashTable (possibly |table|) where |key| has been removed.
    pub unsafe fn remove(
        isolate: Ptr<Isolate>,
        table: Handle_2<Derived>,
        key: DirectHandle<Object, Handle<Object>>,
        was_present: Ptr<bool>,
    ) -> Handle_2<Derived>
    where
        HashTable<Derived, Shape>: FirstProbe + Make<Isolate, Derived, 0> + Rehash<Derived>,
    {
        // DCHECK(table->is_key(get_read_only_roots(), *key));
        let hash = Object::get_hash(key.deref_object());
        if is_undefined_object(hash) {
            *was_present.m() = false;
            return table;
        }
        Self::remove_with_hash(isolate, table, key, was_present, Smi::to_int(hash))
    }

    pub unsafe fn remove_with_hash(
        isolate: Ptr<Isolate>,
        table: Handle_2<Derived>,
        key: DirectHandle<Object, Handle<Object>>,
        was_present: Ptr<bool>,
        hash: i32,
    ) -> Handle_2<Derived>
    where
        HashTable<Derived, Shape>: FirstProbe + Make<Isolate, Derived, 0> + Rehash<Derived>,
    {
        let roots = get_read_only_roots();
        // DCHECK(table->is_key(roots, *key));
        let entry = table.arrow().arrow().cast::<HashTable<Derived, Shape>>().find_entry_read_only_roots::<DirectHandle<Object, Handle<Object>>, { ENTRY_SIZE }, { ELEMENTS_START_INDEX }, { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK }, ObjectHashTableShapeBase>(roots, key, hash);
        if entry.is_not_found() {
            *was_present.m() = false;
            return table;
        }
        *was_present.m() = true;
        table.arrow().arrow().cast::<Self>().remove_entry(entry);
        HashTable::<Derived, Shape>::shrink(isolate, table, 0)
    }

    pub unsafe fn remove_entry(&self, entry: InternalIndex) {
        let roots = get_read_only_roots();
        self.set_the_hole_read_only_roots(
            roots,
            HashTable::<Derived, Shape>::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(entry) as u32,
        );
        self.set_the_hole_read_only_roots(roots, Self::entry_to_value_index(entry) as u32);
        self.element_removed();
    }
}

impl NameToIndexHashTable {
    /// The implementation should be in sync with
    /// CodeStubAssembler::name_to_index_hash_table_lookup.
    pub unsafe fn lookup(&self, key: Tagged<Name>) -> i32 {
        let roots = get_read_only_roots();
        let entry = self.find_entry_read_only_roots::<Tagged<Name>, { HashTable::<Self, NameToIndexShape>::ENTRY_SIZE }, { HashTable::<Self, NameToIndexShape>::ELEMENTS_START_INDEX }, { NameToIndexShape::MATCH_NEEDS_HOLE_CHECK }, NameToIndexShape>(roots, key, key.hash() as i32);
        if entry.is_not_found() {
            return -1;
        }
        cast::<Smi, Object, _, TaggedSmi>(self.get(Self::entry_to_value_index(entry) as u32)).value()
    }
}

impl RegisteredSymbolTable {
    /// Returns the value at entry.
    pub unsafe fn value_at(&self, entry: InternalIndex) -> TaggedObject {
        self.get(Self::entry_to_value_index(entry) as u32)
    }
}

impl NameToIndexHashTable {
    /// Returns the value at entry.
    pub unsafe fn value_at(&self, entry: InternalIndex) -> TaggedObject {
        self.get(Self::entry_to_value_index(entry) as u32)
    }

    pub unsafe fn index_at(&self, entry: InternalIndex) -> i32 {
        let value = self.value_at(entry);
        if HeapObject::is_smi_object(value) {
            let index = Smi::to_int(value);
            rt::dcheck!(0 <= index);
            return index;
        }
        -1
    }
}

pub unsafe fn rehash_object_hash_table_and_gc_if_needed_ephemeron_hash_table(
    isolate: Ptr<Isolate>,
    table: Handle_2<EphemeronHashTable>,
) {
    // Rehash if more than 33% of the entries are deleted entries.
    // TODO(verwaest): Consider to shrink the fixed array in place.
    if table.number_of_deleted_elements() << 1 > table.number_of_elements() {
        table.rehash_ephemeron_hash_table();
    }
    // If we're out of luck, we didn't get a GC recently, and so rehashing
    // isn't enough to avoid a crash.
    if !table.has_sufficient_capacity_to_add(1) {
        let nof = table.number_of_elements().wrapping_add(1);
        let capacity = HashTableBase::compute_capacity(nof);
        if capacity > MAX_CAPACITY {
            for _ in 0..2usize {
                isolate.heap_mut().collect_all_garbage(
                    GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
                    GarbageCollectionReason::FullHashtable,
                    NO_GC_CALLBACK_FLAGS,
                    PerformHeapLimitCheck::new(true),
                );
            }
            table.rehash_ephemeron_hash_table();
        }
    }
}

pub unsafe fn rehash_object_hash_table_and_gc_if_needed<T: Copy, U: Copy, const N: i32, const M: usize, const K: i32>(
    isolate: Ptr<Isolate>,
    table: Handle_2<T>,
) where
    HashTable<T, U>: FirstProbe,
{
    // Rehash if more than 33% of the entries are deleted entries.
    // TODO(verwaest): Consider to shrink the fixed array in place.
    if table.arrow().arrow().cast::<HashTableBase>().number_of_deleted_elements() << 1
        > table.arrow().arrow().cast::<HashTableBase>().number_of_elements()
    {
        table
            .arrow()
            .arrow()
            .cast::<HashTable<T, U>>()
            .rehash::<N, { ELEMENTS_START_INDEX }, ObjectHashTableShapeBase, M, K>();
    }
    // If we're out of luck, we didn't get a GC recently, and so rehashing
    // isn't enough to avoid a crash.
    if !table.arrow().arrow().cast::<HashTable<T, U>>().has_sufficient_capacity_to_add(1) {
        let nof = table.arrow().arrow().cast::<HashTableBase>().number_of_elements().wrapping_add(1);
        let capacity = HashTableBase::compute_capacity(nof);
        if capacity > MAX_CAPACITY {
            for _ in 0..2usize {
                isolate.heap_mut().collect_all_garbage(
                    GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
                    GarbageCollectionReason::FullHashtable,
                    NO_GC_CALLBACK_FLAGS,
                    PerformHeapLimitCheck::new(true),
                );
            }
            table
                .arrow()
                .arrow()
                .cast::<HashTable<T, U>>()
                .rehash::<N, { ELEMENTS_START_INDEX }, ObjectHashTableShapeBase, M, K>();
        }
    }
}

rt::forward!(Ptr<Isolate> as RehashObjectHashTableAndGcIfNeeded<EphemeronHashTable>: rehash_object_hash_table_and_gc_if_needed(isolate: Self, table: Handle_2<EphemeronHashTable>) = rehash_object_hash_table_and_gc_if_needed_ephemeron_hash_table);
rt::forward!(Ptr<Isolate> as RehashObjectHashTableAndGcIfNeeded<ObjectHashTable>: rehash_object_hash_table_and_gc_if_needed(isolate: Self, table: Handle_2<ObjectHashTable>) = rehash_object_hash_table_and_gc_if_needed::<ObjectHashTable, ObjectHashTableShape, { ENTRY_SIZE }, 2, { ObjectHashTableShapeBase::ENTRY_SIZE }>);
rt::forward!(Ptr<Isolate> as RehashObjectHashTableAndGcIfNeeded<ObjectTwoHashTable>: rehash_object_hash_table_and_gc_if_needed(isolate: Self, table: Handle_2<ObjectTwoHashTable>) = rehash_object_hash_table_and_gc_if_needed::<ObjectTwoHashTable, ObjectMultiHashTableShape, { HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::ENTRY_SIZE }, 3, { ObjectMultiHashTableShape::ENTRY_SIZE }>);

pub trait RehashObjectHashTableAndGcIfNeeded<T>: Sized {
    unsafe fn rehash_object_hash_table_and_gc_if_needed(isolate: Ptr<Isolate>, table: Handle_2<T>);
}

pub trait AddEntry: Sized {
    unsafe fn add_entry(&self, entry: InternalIndex, key: TaggedObject, value: TaggedObject);
}

impl ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape> {
    pub unsafe fn add_entry(&self, entry: InternalIndex, key: TaggedObject, value: TaggedObject) {
        let self_ = self.p().cast::<EphemeronHashTable>();
        self_.set_key(
            HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                { ENTRY_SIZE },
                { ELEMENTS_START_INDEX },
            >(entry),
            key,
        );
        self_.set_value(Self::entry_to_value_index(entry) as u32, value, DEFAULT_MODE);
        self_.element_added();
    }
}

impl ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape> {
    pub unsafe fn add_entry(&self, entry: InternalIndex, key: TaggedObject, value: TaggedObject) {
        let self_ = self.p().cast::<ObjectHashTable>();
        self_.set_key(
            HashTable::<ObjectHashTable, ObjectHashTableShape>::entry_to_index::<
                { ENTRY_SIZE },
                { ELEMENTS_START_INDEX },
            >(entry),
            key,
        );
        self_.set_value(Self::entry_to_value_index(entry) as u32, value, DEFAULT_MODE);
        self_.element_added();
    }
}

rt::forward!(ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape> as AddEntry: add_entry(&self, entry: InternalIndex, key: TaggedObject, value: TaggedObject) = Self::add_entry);
rt::forward!(ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape> as AddEntry: add_entry(&self, entry: InternalIndex, key: TaggedObject, value: TaggedObject) = Self::add_entry);

impl ObjectMultiHashTableBase {
    /// Returns the values associated with the given key. Return an std::array of
    /// holes if not found.
    pub unsafe fn lookup(&self, key: DirectHandle<Object, Handle<Object>>) -> array<TaggedObject, 2> {
        let roots = get_read_only_roots();
        // DCHECK(this->is_key(roots, *key));
        let hash_obj = Object::get_hash(key.deref_object());
        if is_undefined_object(hash_obj) {
            return array::<TaggedObject, 2> {
                __elems: [
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                ],
            };
        }
        let hash = Smi::to_int(hash_obj);
        let entry = self.find_entry_read_only_roots::<DirectHandle<Object, Handle<Object>>, { HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::ENTRY_SIZE }, { ELEMENTS_START_INDEX }, { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK }, ObjectHashTableShapeBase>(roots, key, hash);
        if entry.is_not_found() {
            return array::<TaggedObject, 2> {
                __elems: [
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                ],
            };
        }
        let start_index = HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::entry_to_index::<
            { HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::ENTRY_SIZE },
            { ELEMENTS_START_INDEX },
        >(entry)
        .wrapping_add(ObjectHashTableShapeBase::ENTRY_VALUE_INDEX);
        let values = array::<TaggedObject, 2>::new();
        for i in 0..2i32 {
            *values.index_mut(i as usize).m() = self.get(start_index.wrapping_add(i) as u32);
            // DCHECK(!is_the_hole(values[i]));
        }
        values
    }

    /// Adds or overwrites the values associated with the given key.
    pub unsafe fn put(
        isolate: Ptr<Isolate>,
        mut table: Handle_2<ObjectTwoHashTable>,
        key: DirectHandle<Object, Handle<Object>>,
        values: Ptr<array_2>,
    ) -> Handle_2<ObjectTwoHashTable> {
        let roots = ReadOnlyRoots::from_isolate(isolate);
        // DCHECK(table->is_key(roots, *key));
        let hash = Object::get_or_create_hash(key.deref_object(), isolate).value();
        let mut entry = table.find_entry_read_only_roots::<DirectHandle<Object, Handle<Object>>, { HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::ENTRY_SIZE }, { ELEMENTS_START_INDEX }, { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK }, ObjectHashTableShapeBase>(roots, key, hash);
        // Overwrite values if entry is found.
        if entry.is_found() {
            table.set_entry_values(entry, values);
            return table;
        }
        rehash_object_hash_table_and_gc_if_needed::<
            _,
            ObjectMultiHashTableShape,
            { HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::ENTRY_SIZE },
            3,
            { ObjectMultiHashTableShape::ENTRY_SIZE },
        >(isolate, table);
        // Check whether the hash table should be extended.
        table = HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::ensure_capacity::<_, 0>(
            isolate,
            table,
            1,
            AllocationType::Young,
        );
        entry = table.find_insertion_entry::<Isolate, { HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(isolate, hash as u32);
        table.set_value(
            HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::entry_to_index::<
                { HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::ENTRY_SIZE },
                { ELEMENTS_START_INDEX },
            >(entry) as u32,
            key.deref_object(),
            DEFAULT_MODE,
        );
        table.set_entry_values(entry, values);
        table
    }

    pub unsafe fn set_entry_values(&self, entry: InternalIndex, values: Ptr<array_2>) {
        let start_index = Self::entry_to_value_index_start(entry);
        for i in 0..2i32 {
            self.set_value(
                start_index.wrapping_add(i) as u32,
                (*values.index(i as usize)).deref_object(),
                DEFAULT_MODE,
            );
        }
    }
}

impl ObjectHashSet {
    pub unsafe fn add(
        isolate: Ptr<Isolate>,
        mut set: Handle_2<Self>,
        key: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<Self> {
        let hash = Object::get_or_create_hash(key.deref_object(), isolate).value();
        if !set.has_with_hash(isolate, key, hash) {
            set =
                HashTable::<Self, ObjectHashSetShape>::ensure_capacity::<_, 0>(isolate, set, 1, AllocationType::Young);
            let entry = set.find_insertion_entry::<Isolate, { HashTable::<Self, ObjectHashSetShape>::ENTRY_SIZE }, { HashTable::<Self, ObjectHashSetShape>::ELEMENTS_START_INDEX }>(isolate, hash as u32);
            set.set_value(
                HashTable::<Self, ObjectHashSetShape>::entry_to_index::<
                    { HashTable::<Self, ObjectHashSetShape>::ENTRY_SIZE },
                    { HashTable::<Self, ObjectHashSetShape>::ELEMENTS_START_INDEX },
                >(entry) as u32,
                key.deref_object(),
                DEFAULT_MODE,
            );
            set.element_added();
        }
        set
    }
}

impl JSSet {
    pub unsafe fn initialize(set: DirectHandle<Self>, isolate: Ptr<Isolate>) {
        let table = <DirectHandle<OrderedHashSet>>::from_handle(isolate.factory().new_ordered_hash_set());
        set.set_table(TaggedObject::from_tagged_impl(table.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn clear(isolate: Ptr<Isolate>, set: DirectHandle<Self>) {
        let mut table =
            Handle_2::with_object(cast::<OrderedHashSet, Object, _, Tagged<OrderedHashSet>>(set.table()), isolate);
        table = OrderedHashTable::<OrderedHashSet, 1>::clear::<
            { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
            { OrderedHashSet::PREFIX_SIZE },
        >(isolate, table);
        set.set_table(TaggedObject::from_tagged_impl(table.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn rehash(&self, isolate: Ptr<Isolate>) {
        let table_handle =
            Handle_2::with_object(cast::<OrderedHashSet, Object, _, Tagged<OrderedHashSet>>(self.table()), isolate);
        let new_table = <DirectHandle<OrderedHashSet>>::from_handle(
            OrderedHashSet::rehash::<_, MaybeHandle<OrderedHashSet>>(isolate, table_handle).to_handle_checked(),
        );
        self.set_table(
            TaggedObject::from_tagged_impl(new_table.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

impl JSMap {
    pub unsafe fn initialize(map: DirectHandle<Self>, isolate: Ptr<Isolate>) {
        let table = <DirectHandle<OrderedHashMap>>::from_handle(isolate.factory().new_ordered_hash_map());
        map.set_table(TaggedObject::from_tagged_impl(table.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn clear(isolate: Ptr<Isolate>, map: DirectHandle<Self>) {
        let mut table =
            Handle_2::with_object(cast::<OrderedHashMap, Object, _, Tagged<OrderedHashMap>>(map.table()), isolate);
        table = OrderedHashTable::<OrderedHashMap, 2>::clear::<
            { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
            { OrderedHashMap::PREFIX_SIZE },
        >(isolate, table);
        map.set_table(TaggedObject::from_tagged_impl(table.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn rehash(&self, isolate: Ptr<Isolate>) {
        let table_handle =
            Handle_2::with_object(cast::<OrderedHashMap, Object, _, Tagged<OrderedHashMap>>(self.table()), isolate);
        let new_table = <DirectHandle<OrderedHashMap>>::from_handle(
            OrderedHashMap::rehash::<_, MaybeHandle<OrderedHashMap>>(isolate, table_handle).to_handle_checked(),
        );
        self.set_table(
            TaggedObject::from_tagged_impl(new_table.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

impl JSWeakCollection {
    pub unsafe fn initialize(weak_collection: DirectHandle<Self>, isolate: Ptr<Isolate>) {
        let table = <DirectHandle<EphemeronHashTable>>::from_handle(HashTable::<
            EphemeronHashTable,
            EphemeronHashTableShape,
        >::make(
            isolate,
            0,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        ));
        weak_collection
            .set_table(TaggedObject::from_tagged_impl(table.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn set(
        weak_collection: DirectHandle<Self>,
        key: DirectHandle<Object, Handle<Object>>,
        value: DirectHandle<Object, Handle<Object>>,
        hash: i32,
    ) {
        rt::dcheck!(is_js_receiver(key.deref_object()) || is_symbol(key.deref_object()));
        let table = Handle_2::with_object(
            cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(weak_collection.table()),
            Isolate::Current(),
        );
        // DCHECK(table->is_key(get_read_only_roots(), *key));
        let new_table = <DirectHandle<EphemeronHashTable>>::from_handle(ObjectHashTableBase::<
            EphemeronHashTable,
            EphemeronHashTableShape,
        >::put_with_hash(
            Isolate::Current(), table, key, value, hash
        ));
        weak_collection.set_table(
            TaggedObject::from_tagged_impl(new_table.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if table.deref().base.base.ne(new_table.deref().base.base) {
            // Zap the old table since we didn't record slots for its elements.
            ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::fill_entries_with_holes(<DirectHandle<
                EphemeronHashTable,
            >>::from_handle(
                table
            ));
        }
    }

    pub unsafe fn delete(
        weak_collection: DirectHandle<Self>,
        key: DirectHandle<Object, Handle<Object>>,
        hash: i32,
    ) -> bool {
        rt::dcheck!(is_js_receiver(key.deref_object()) || is_symbol(key.deref_object()));
        let table = Handle_2::with_object(
            cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(weak_collection.table()),
            Isolate::Current(),
        );
        // DCHECK(table->is_key(get_read_only_roots(), *key));
        let mut was_present = false;
        let new_table =
            <DirectHandle<EphemeronHashTable>>::from_handle(ObjectHashTableBase::<
                EphemeronHashTable,
                EphemeronHashTableShape,
            >::remove_with_hash(
                Isolate::Current(), table, key, was_present.p(), hash
            ));
        weak_collection.set_table(
            TaggedObject::from_tagged_impl(new_table.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if table.deref().base.base.ne(new_table.deref().base.base) {
            // Zap the old table since we didn't record slots for its elements.
            ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::fill_entries_with_holes(<DirectHandle<
                EphemeronHashTable,
            >>::from_handle(
                table
            ));
        }
        was_present
    }

    pub unsafe fn get_entries(holder: DirectHandle<Self>, mut max_entries: u32) -> DirectHandle<JSArray> {
        let isolate = Isolate::Current();
        let table = <DirectHandle<EphemeronHashTable>>::with_object(
            cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(holder.table()),
            isolate,
        );
        if max_entries == 0 || max_entries > table.number_of_elements() {
            max_entries = table.number_of_elements();
        }
        let values_per_entry: i32 = if is_js_weak_map_heap_object(holder.deref().base) { 2 } else { 1 };
        let entries = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            max_entries.wrapping_mul(values_per_entry as u32),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        // Recompute max_values because GC could have removed elements from the table.
        if max_entries > table.number_of_elements() {
            max_entries = table.number_of_elements();
        }
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let mut count: u32 = 0;
        let mut i: u32 = 0;
        while (count / values_per_entry as u32) < max_entries && i < table.capacity() {
            let mut key = TaggedObject::new();
            if table.to_key_read_only_roots::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }, BaseShape<DirectHandle<Object, Handle<Object>>>>(roots, InternalIndex::new(i as usize), key.p()) {
                entries.set_value(count, key, DEFAULT_MODE);
                count = count.wrapping_add(1);
                if values_per_entry > 1 {
                    let value = table.lookup(direct_handle_tagged(key, isolate));
                    entries.set_value(count, value, DEFAULT_MODE);
                    count = count.wrapping_add(1);
                }
            }
            i += 1;
        }
        rt::dcheck!(max_entries.wrapping_mul(values_per_entry as u32) == count);
        DirectHandle::from_handle(isolate.factory().new_js_array_with_elements(
            DirectHandle::from_direct_handle_fixed_array(entries),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ))
    }
}

impl JSDisposableStackBase {
    pub unsafe fn initialize_js_disposable_stack_base(isolate: Ptr<Isolate>, disposable_stack: DirectHandle<Self>) {
        let array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            0,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        disposable_stack.set_stack(array.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        disposable_stack.set_needs_await(false);
        disposable_stack.set_has_awaited(false);
        disposable_stack.set_suppressed_error_created(false);
        disposable_stack.set_length(0);
        disposable_stack.set_state(DisposableStackState::Pending);
        disposable_stack.set_error(
            TaggedUnion::from_tagged(isolate.factory().uninitialized_value().deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        disposable_stack.set_error_message(
            TaggedUnion::from_tagged(isolate.factory().uninitialized_value().deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

impl PropertyCell {
    pub unsafe fn clear_and_invalidate(&self, isolate: Ptr<Isolate>) {
        rt::dcheck!(!is_property_cell_hole_object(self.value()));
        let mut details = self.property_details();
        details = details.set_cell_type(PropertyCellType::Constant);
        self.transition(
            details,
            DirectHandle::<Object, Handle<Object>>::from_handle_property_cell_hole(
                isolate.factory().property_cell_hole_value(),
            ),
        );
        DependentCode::deoptimize_dependency_groups_tagged_property_cell(
            isolate,
            Tagged::from_ptr(self.p()),
            Flags::from_flag(DependentCode::PROPERTY_CELL_CHANGED_GROUP),
        );
    }

    /// If {original_details} and {original_value} describe an AccessorPair whose
    /// getter is an API function template with a cached property name, invalidates
    /// and replaces the cached property cell in {dictionary} if present and
    /// configured as a data property.
    pub unsafe fn invalidate_cached_property_if_needed(
        isolate: Ptr<Isolate>,
        dictionary: DirectHandle<GlobalDictionary>,
        original_details: PropertyDetails,
        original_value: DirectHandle<Object, Handle<Object>>,
    ) {
        if !matches!(original_details.kind(), PropertyKind::Accessor) {
            return;
        }
        let mut accessor_pair = <Tagged<AccessorPair>>::new();
        if !try_cast::<
            AccessorPair,
            Object,
            _,
            _,
            CastTraitsImpl<AccessorPair>,
            CastTraitsAccessorPair,
            (),
            _,
            CastTraitsAccessorPair,
            (),
            _,
            _,
            _,
            _,
        >(original_value.deref_object(), accessor_pair.p())
        {
            return;
        }
        let maybe_cached_name = FunctionTemplateInfo::try_get_cached_property_name(isolate, accessor_pair.getter());
        if !maybe_cached_name.base.base.base.base.base.has_value() {
            return;
        }
        let cached_entry = dictionary.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }, { GlobalDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, GlobalDictionaryShape, BaseNameDictionaryShape>(isolate, direct_handle_tagged::<Name, _, Handle_2<Name>>(*maybe_cached_name.deref_mut_2(), isolate));
        if cached_entry.is_not_found() {
            return;
        }
        let cached_cell = <DirectHandle<Self>>::with_object(dictionary.cell_at(cached_entry), isolate);
        if is_property_cell_hole_object(cached_cell.value()) {
            return;
        }
        if !matches!(cached_cell.property_details().kind(), PropertyKind::Data) {
            return;
        }
        let new_cached_cell = isolate.factory().new_property_cell(
            direct_handle_tagged(cached_cell.name(), isolate),
            cached_cell.property_details(),
            direct_handle_tagged(cached_cell.value(), isolate),
            AllocationType::Old,
        );
        dictionary.value_at_put(cached_entry, TaggedObject::from_tagged_impl(new_cached_cell.deref().base.base));
        cached_cell.clear_and_invalidate(isolate);
    }

    pub unsafe fn invalidate_and_replace_entry(
        isolate: Ptr<Isolate>,
        dictionary: DirectHandle<GlobalDictionary>,
        entry: InternalIndex,
        new_details: PropertyDetails,
        new_value: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<Self> {
        let cell = <DirectHandle<Self>>::with_object(dictionary.cell_at(entry), isolate);
        let name = <DirectHandle<Name>>::with_object(cell.name(), isolate);
        let original_details = cell.property_details();
        let original_value = DirectHandle::<Object, Handle<Object>>::with_object_object(cell.value(), isolate);
        rt::dcheck!(original_details.is_configurable());
        rt::dcheck!(!is_any_hole(original_value.deref_object()));
        // Swap with a new property cell.
        let new_cell = isolate.factory().new_property_cell(name, new_details, new_value, AllocationType::Old);
        dictionary.value_at_put(entry, TaggedObject::from_tagged_impl(new_cell.deref().base.base));
        cell.clear_and_invalidate(isolate);
        Self::invalidate_cached_property_if_needed(isolate, dictionary, original_details, original_value);
        new_cell
    }
}

pub unsafe fn remains_constant_type(cell: Tagged<PropertyCell>, value: TaggedObject) -> bool {
    // TODO(dcarney): double->smi and smi->double transition from kConstant
    if is_smi_object(cell.value()) && is_smi_object(value) {
        return true;
    } else if is_heap_object(cell.value()) && is_heap_object(value) {
        let map = cast::<HeapObject, Object, _, TaggedHeapObject>(value).map();
        return cast::<HeapObject, Object, _, TaggedHeapObject>(cell.value()).map().base.base.eq(map.base.base)
            && map.is_stable();
    }
    false
}

impl PropertyCell {
    pub unsafe fn initial_type(isolate: Ptr<Isolate>, value: TaggedObject) -> PropertyCellType {
        if is_undefined_object(value) { PropertyCellType::Undefined } else { PropertyCellType::Constant }
    }

    /// Computes the new type of the cell's contents for the given value, but
    /// without actually modifying the details.
    pub unsafe fn updated_type(
        isolate: Ptr<Isolate>,
        cell: Tagged<Self>,
        value: TaggedObject,
        details: PropertyDetails,
    ) -> PropertyCellType {
        rt::dcheck!(!is_any_hole(value));
        // DCHECK(!is_any_hole(cell->value()));
        let on = details.cell_type();
        match on {
            PropertyCellType::Undefined => PropertyCellType::Constant,
            PropertyCellType::Constant | PropertyCellType::ConstantType | PropertyCellType::Mutable => {
                if on == PropertyCellType::Constant {
                    if value.eq(cell.value().base) {
                        return PropertyCellType::Constant;
                    }
                }
                if matches!(on, PropertyCellType::Constant | PropertyCellType::ConstantType) {
                    if remains_constant_type(cell, value) {
                        return PropertyCellType::ConstantType;
                    }
                }
                PropertyCellType::Mutable
            }
            PropertyCellType::InTransition => unreachable!(),
        }
    }

    /// Prepares property cell at given entry for receiving given value and sets
    /// that value.  As a result the old cell could be invalidated and/or dependent
    /// code could be deoptimized. Returns the (possibly new) property cell.
    pub unsafe fn prepare_for_and_set_value(
        isolate: Ptr<Isolate>,
        dictionary: DirectHandle<GlobalDictionary>,
        entry: InternalIndex,
        value: DirectHandle<Object, Handle<Object>>,
        mut details: PropertyDetails,
    ) -> Handle_2<Self> {
        rt::dcheck!(!is_any_hole(value.deref_object()));
        let raw_cell = dictionary.cell_at(entry);
        check!(!is_any_hole(raw_cell.value()), c"!IsAnyHole(raw_cell->value())");
        let original_details = raw_cell.property_details();
        // Data accesses could be cached in ics or optimized code.
        let invalidate =
            matches!(original_details.kind(), PropertyKind::Data) && matches!(details.kind(), PropertyKind::Accessor);
        let index = original_details.dictionary_index();
        rt::dcheck!(0 < index);
        details = details.set_index(index);
        let new_type = Self::updated_type(isolate, raw_cell, value.deref_object(), original_details);
        details = details.set_cell_type(new_type);
        let mut cell = Handle_2::with_object(raw_cell, isolate);
        if invalidate {
            cell = Self::invalidate_and_replace_entry(isolate, dictionary, entry, details, value);
        } else {
            let original_value = DirectHandle::<Object, Handle<Object>>::with_object_object(cell.value(), isolate);
            cell.transition(details, value);
            // Deopt when transitioning from a constant type or when making a writable
            // property read-only. Making a read-only property writable again is not
            // interesting because Turbofan does not currently rely on read-only unless
            // the property is also configurable, in which case it will stay read-only
            // forever.
            if original_details.cell_type() != new_type || (!original_details.is_read_only() && details.is_read_only())
            {
                DependentCode::deoptimize_dependency_groups_tagged_property_cell(
                    isolate,
                    cell.deref(),
                    Flags::from_flag(DependentCode::PROPERTY_CELL_CHANGED_GROUP),
                );
            }
            Self::invalidate_cached_property_if_needed(isolate, dictionary, original_details, original_value);
        }
        cell
    }

    /// For protectors:
    pub unsafe fn invalidate_protector(&self, isolate: Ptr<Isolate>) {
        if self.value().ne(Smi::from_int(Protectors::PROTECTOR_INVALID).base) {
            // DCHECK_EQ(value(), Smi::from_int(Protectors::PROTECTOR_VALID));
            self.set_value_release_store_tag(
                TaggedObject::from_tagged_impl(Smi::from_int(Protectors::PROTECTOR_INVALID).base),
                RELEASE_STORE,
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
            DependentCode::deoptimize_dependency_groups_tagged_property_cell(
                isolate,
                Tagged::from_ptr(self.p()),
                Flags::from_flag(DependentCode::PROPERTY_CELL_CHANGED_GROUP),
            );
        }
    }

    /// Whether or not the {details} and {value} fit together. This is an
    /// approximation with false positives.
    pub unsafe fn check_data_is_compatible(details: PropertyDetails, value: TaggedObject) -> bool {
        let cell_type = details.cell_type();
        let _cmp = !matches!(cell_type, PropertyCellType::InTransition);
        rt::check!(_cmp, v8_fatal, c"cell_type != PropertyCellType::kInTransition");
        if is_property_cell_hole_object(value) {
            let _cmp = matches!(cell_type, PropertyCellType::Constant);
            rt::check!(_cmp, v8_fatal, c"cell_type == PropertyCellType::kConstant");
        } else {
            check_eq!(
                is_accessor_info(value) || is_accessor_pair(value),
                matches!(details.kind(), PropertyKind::Accessor),
                c"IsAccessorInfo(value) || IsAccessorPair(value) == details.kind() == PropertyKind::kAccessor"
            );
            rt::dcheck!(!matches!(cell_type, PropertyCellType::Undefined) || is_undefined_object(value));
        }
        true
    }
}

impl JSGeneratorObject {
    pub unsafe fn code_offset(&self) -> i32 {
        rt::dcheck!(HeapObject::is_smi_object(self.input_or_debug_pos()));
        let mut code_offset = Smi::to_int(self.input_or_debug_pos());
        // The stored bytecode offset is relative to a different base than what
        // is used in the source position table, hence the subtraction.
        code_offset = code_offset.wrapping_sub(BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG);
        code_offset
    }

    /// For suspended generators: the source position at which the generator
    /// is suspended.
    pub unsafe fn source_position(&self) -> i32 {
        check!(self.is_suspended(), c"is_suspended()");
        // DCHECK(function()->shared()->has_bytecode_array());
        let isolate = Isolate::Current();
        // DCHECK(function() ->shared() ->GetBytecodeArray(isolate) ->has_source_position_table());
        let bytecode = self.function().shared().get_bytecode_array_isolate(isolate);
        bytecode.source_position(self.code_offset())
    }
}

impl AccessCheckInfo {
    pub unsafe fn get(isolate: Ptr<Isolate>, receiver: DirectHandle<JSObject>) -> Tagged<Self> {
        // DCHECK(receiver->map()->is_access_check_needed());
        let maybe_constructor = receiver.map().get_constructor();
        if is_function_template_info(maybe_constructor) {
            let data_obj = TaggedObject::from_tagged_impl(
                cast::<FunctionTemplateInfo, Object, _, Tagged<FunctionTemplateInfo>>(maybe_constructor)
                    .get_access_check_info()
                    .base
                    .base,
            );
            if is_undefined_object(data_obj) {
                return Tagged::new();
            }
            return cast::<Self, Object, _, _>(data_obj);
        }
        // Might happen for a detached context.
        if !is_js_function(maybe_constructor) {
            return Tagged::new();
        }
        let constructor = cast::<JSFunction, Object, _, Tagged<JSFunction>>(maybe_constructor);
        // Might happen for the debug context.
        if !constructor.shared().is_api_function() {
            return Tagged::new();
        }
        let data_obj =
            TaggedObject::from_tagged_impl(constructor.shared().api_func_data().get_access_check_info().base.base);
        if is_undefined_object(data_obj) {
            return Tagged::new();
        }
        cast::<Self, Object, _, _>(data_obj)
    }
}

impl Smi {
    pub unsafe fn lexicographic_compare(isolate: Ptr<Isolate>, x: TaggedSmi, y: TaggedSmi) -> usize {
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        let x_value = Self::to_int(TaggedObject::from_tagged_impl(x.base));
        let y_value = Self::to_int(TaggedObject::from_tagged_impl(y.base));
        // If the integers are equal so are the string representations.
        if x_value == y_value {
            return Self::from_int(0).ptr();
        }
        // If one of the integers is zero the normal integer order is the
        // same as the lexicographic order of the string representations.
        if x_value == 0 || y_value == 0 {
            return Self::from_int(if x_value < y_value { -1 } else { 1 }).ptr();
        }
        // If only one of the integers is negative the negative number is
        // smallest because the char code of '-' is less than the char code
        // of any digit.  Otherwise, we make both values positive.

        // Use unsigned values otherwise the logic is incorrect for -MIN_INT on
        // architectures using 32-bit Smis.
        let mut x_scaled = x_value as u32;
        let mut y_scaled = y_value as u32;
        if x_value < 0 {
            if y_value >= 0 {
                return Self::from_int(-1).ptr();
            } else {
                y_scaled = negate_with_wraparound(y_value) as u32;
            }
            x_scaled = negate_with_wraparound(x_value) as u32;
        } else if y_value < 0 {
            return Self::from_int(1).ptr();
        }
        // clang-format off
        // clang-format on

        // If the integers have the same number of decimal digits they can be
        // compared directly as the numeric order is the same as the
        // lexicographic order.  If one integer has fewer digits, it is scaled
        // by some power of 10 to have the same number of digits as the longer
        // integer.  If the scaled integers are equal it means the shorter
        // integer comes first in the lexicographic order.

        // From http://graphics.stanford.edu/~seander/bithacks.html#IntegerLog10
        let x_log2 = 31u32.wrapping_sub(count_leading_zeros_u32(x_scaled)) as i32;
        let mut x_log10 = x_log2.wrapping_add(1).wrapping_mul(1233) >> 12;
        x_log10 = x_log10.wrapping_sub((x_scaled < *POWERS_OF10.p().cast::<u32>().offset(x_log10 as isize)) as i32);
        let y_log2 = 31u32.wrapping_sub(count_leading_zeros_u32(y_scaled)) as i32;
        let mut y_log10 = y_log2.wrapping_add(1).wrapping_mul(1233) >> 12;
        y_log10 = y_log10.wrapping_sub((y_scaled < *POWERS_OF10.p().cast::<u32>().offset(y_log10 as isize)) as i32);
        let mut tie: i32 = 0;
        if x_log10 < y_log10 {
            // X has fewer digits.  We would like to simply scale up X but that
            // might overflow, e.g when comparing 9 with 1_000_000_000, 9 would
            // be scaled up to 9_000_000_000. So we scale up by the next
            // smallest power and scale down Y to drop one digit. It is OK to
            // drop one digit from the longer integer since the final digit is
            // past the length of the shorter integer.
            x_scaled = x_scaled.wrapping_mul(
                *POWERS_OF10.p().cast::<u32>().offset(y_log10.wrapping_sub(x_log10).wrapping_sub(1) as isize),
            );
            y_scaled /= 10;
            tie = -1;
        } else if y_log10 < x_log10 {
            y_scaled = y_scaled.wrapping_mul(
                *POWERS_OF10.p().cast::<u32>().offset(x_log10.wrapping_sub(y_log10).wrapping_sub(1) as isize),
            );
            x_scaled /= 10;
            tie = 1;
        }
        if x_scaled < y_scaled {
            return Self::from_int(-1).ptr();
        }
        if x_scaled > y_scaled {
            return Self::from_int(1).ptr();
        }
        Self::from_int(tie).ptr()
    }
}

/// clang-format off
pub static POWERS_OF10: rt::Const<[u32; 10]> = rt::Const::new([
    1,
    10,
    100,
    1000,
    10 * 1000,
    100 * 1000,
    1000 * 1000,
    10 * 1000 * 1000,
    100 * 1000 * 1000,
    1000 * 1000 * 1000,
]);

impl MapWord {
    pub unsafe fn is_map_or_forwarded(map: Tagged<Map>) -> bool {
        let map_word = map.map_word(RELAXED_LOAD);
        if map_word.is_forwarding_address() {
            // During GC we can't access forwarded maps without synchronization.
            return true;
        }
        // The meta map might be moved away by GC too but we can read instance
        // type from both old and new location as it can't change.
        instance_type::is_map(map_word.to_map().instance_type())
    }
}

const STRING_LENGTH: usize = core::mem::offset_of!(String, length);

const CHARS: usize = core::mem::offset_of!(SeqOneByteString, flexible_array_member_data);

const PARENT: usize = core::mem::offset_of!(SlicedString, parent);

const OFFSET: usize = core::mem::offset_of!(SlicedString, offset);

/// A separator of up to so many characters is one word.
const SHORT: usize = 8;

/// Where a text is written on: at the next element, with a separator before it or not.
struct Place {
    element: usize,
    sink: *mut u8,
    needs_separator: bool,
}

/// Whether these are characters of one byte that stand in the string itself.
#[inline(always)]
pub unsafe fn is_sequential_one_byte(string: usize) -> bool {
    type_of(string) & (IS_NOT_STRING_MASK | STRING_REPRESENTATION_AND_ENCODING_MASK) as u32
        == (STRING_TAG | SEQ_ONE_BYTE_STRING_TAG) as u32
}

/// Where the characters of a string begin if they are one-byte and stand in it, or in the string that it is a slice of. Else 0.
#[inline(always)]
pub unsafe fn usual_characters(string: usize) -> usize {
    if is_sequential_one_byte(string) {
        return string.wrapping_add(CHARS - TAG);
    }
    let parent = object_at(string, PARENT);
    if type_of(string) == instance_types::SLICED_ONE_BYTE_STRING_TYPE as u32 && is_sequential_one_byte(parent) {
        return parent.wrapping_add(CHARS - TAG).wrapping_add((word(string, OFFSET) >> 1) as usize);
    }
    0
}

/// Goes on as long as the elements are short strings of the usual kind and there is space for whole blocks. The last ones need exact copies.
#[inline(never)]
unsafe fn write_short_strings(
    place: *mut Place,
    elements_end: usize,
    sink_end: usize,
    separator: u64,
    separator_length: usize,
) {
    // Not from the end: behind the last object of the cage begin the next 4 GB.
    let cage = (*place).element & CAGE;
    let last_start = sink_end.wrapping_sub(SHORT + BLOCK);
    let mut element = (*place).element;
    let mut sink = (*place).sink;
    let mut before = if (*place).needs_separator { separator_length } else { 0 };
    while element != elements_end {
        let value = *(element as *const u32);
        if value & TAG as u32 == 0 || sink as usize > last_start {
            break;
        }
        let string = cage.wrapping_add(value as usize);
        let length = word(string, STRING_LENGTH) as usize;
        let chars = usual_characters(string);
        if chars == 0 || length > BLOCK || !is_on_one_page(chars) {
            break;
        }
        sink.cast::<u64>().write_unaligned(separator);
        sink = sink.wrapping_add(before);
        copy_block(sink, chars);
        sink = sink.wrapping_add(length);
        before = separator_length;
        element = element.wrapping_add(4);
    }
    (*place).needs_separator = (*place).needs_separator || element != (*place).element;
    (*place).element = element;
    (*place).sink = sink;
}

const CHECKED: () = assert!(CHARS == STRING_LENGTH + 4 && LENGTH == 4 && FIRST == size_of::<FixedArrayBase>());
