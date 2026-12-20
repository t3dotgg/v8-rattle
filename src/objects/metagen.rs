// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/metagen.cc

use crate::imports::cerr;
use crate::lib::fstream::basic_ofstream;
use crate::lib::ios::ios_base;
use crate::lib::memory::allocator;
use crate::lib::ostream::{print_str, shl_2};
use crate::lib::string::{CharTraitsI8, add_str_string, basic_string};
use crate::src::debug::debug_wasm_objects::WasmValueObject;
use crate::src::ic::handler_configuration::{LoadHandler, StoreHandler};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessCheckInfo, AccessorInfo, InterceptorInfo};
use crate::src::objects::arguments::{
    AliasedArgumentsEntry, JSArgumentsObject, JSSloppyArgumentsObject, JSStrictArgumentsObject, SloppyArgumentsElements,
};
use crate::src::objects::bigint::{BigInt, BigIntBase, FreshlyAllocatedBigInt};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::{Code, CodeWrapper, GcSafeCode};
use crate::src::objects::compilation_cache_table::CompilationCacheTable;
use crate::src::objects::contexts::{
    AwaitContext, BlockContext, CatchContext, Context, ContextCell, DebugEvaluateContext, EvalContext, FunctionContext,
    ModuleContext, NativeContext, ScriptContext, ScriptContextTable, WithContext,
};
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::debug_objects::{
    BreakPoint, BreakPointInfo, CoverageInfo, DebugInfo, DebugScriptScopeInfo, ErrorStackData, StackFrameInfo,
    StackTraceInfo,
};
use crate::src::objects::deoptimization_data::{
    DeoptimizationData, DeoptimizationFrameTranslation, DeoptimizationLiteralArray,
};
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::{DescriptorArray, DescriptorLookupTable, EnumCache};
use crate::src::objects::dictionary::{
    GlobalDictionary, NameDictionary, NumberDictionary, SimpleNameDictionary, SimpleNumberDictionary,
};
use crate::src::objects::embedder_data_array::EmbedderDataArray;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata, FeedbackVector};
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, FixedArrayExact, ProtectedFixedArray, ProtectedWeakFixedArray, TrustedFixedArray,
    TrustedWeakFixedArray, WeakArrayList, WeakFixedArray, WeakHomomorphicFixedArray,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray, TrustedByteArray, TrustedFixedAddressArray};
use crate::src::objects::foreign::{Foreign, TrustedForeign};
use crate::src::objects::free_space::{Filler, FreeSpace};
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::{
    EphemeronHashTable, HashTableBase, NameToIndexHashTable, ObjectHashSet, ObjectHashTable, ObjectTwoHashTable,
    RegisteredSymbolTable,
};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{
    ArgumentsMarker, BasicBlockCountersMarker, ExceptionHole, HashTableHole, Hole, OptimizedOut, PromiseHole,
    PropertyCellHole, SelfReferenceMarker, StaleRegister, TdzHole, TerminationException, TheHole, UninitializedHole,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array::{JSArray, JSArrayConstructor, JSArrayIterator, TemplateLiteralObject};
use crate::src::objects::js_array_buffer::{
    Bigint64TypedArrayConstructor, Biguint64TypedArrayConstructor, Float16TypedArrayConstructor,
    Float32TypedArrayConstructor, Float64TypedArrayConstructor, Int16TypedArrayConstructor, Int32TypedArrayConstructor,
    Int8TypedArrayConstructor, JSArrayBuffer, JSArrayBufferView, JSDataView, JSDataViewOrRabGsabDataView,
    JSDetachedTypedArray, JSRabGsabDataView, JSTypedArray, TypedArrayConstructor, Uint16TypedArrayConstructor,
    Uint32TypedArrayConstructor, Uint8ClampedTypedArrayConstructor, Uint8JSTypedArray, Uint8TypedArrayConstructor,
};
use crate::src::objects::js_break_iterator::JSV8BreakIterator;
use crate::src::objects::js_collator::JSCollator;
use crate::src::objects::js_collection::{
    JSCollection, JSMap, JSMapIterator, JSMapKeyIterator, JSMapKeyValueIterator, JSMapValueIterator, JSSet,
    JSSetIterator, JSSetKeyValueIterator, JSSetValueIterator, JSWeakCollection, JSWeakMap, JSWeakSet,
};
use crate::src::objects::js_collection_iterator::JSCollectionIterator;
use crate::src::objects::js_date_time_format::JSDateTimeFormat;
use crate::src::objects::js_display_names::JSDisplayNames;
use crate::src::objects::js_disposable_stack::{JSAsyncDisposableStack, JSDisposableStackBase, JSSyncDisposableStack};
use crate::src::objects::js_duration_format::JSDurationFormat;
use crate::src::objects::js_function::{
    JSBoundFunction, JSClassConstructor, JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction,
    JSFunctionWithPrototype, JSFunctionWithoutPrototype, JSWrappedFunction,
};
use crate::src::objects::js_generator::{
    AsyncGeneratorRequest, JSAsyncFunctionObject, JSAsyncGeneratorObject, JSGeneratorObject,
};
use crate::src::objects::js_interceptor_map::JSInterceptorMap;
use crate::src::objects::js_iterator_helpers::{
    JSIteratorConcatHelper, JSIteratorDropHelper, JSIteratorFilterHelper, JSIteratorFlatMapHelper, JSIteratorHelper,
    JSIteratorHelperSimple, JSIteratorMapHelper, JSIteratorTakeHelper, JSIteratorZipHelper, JSIteratorZipKeyedHelper,
};
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::js_locale::JSLocale;
use crate::src::objects::js_number_format::JSNumberFormat;
use crate::src::objects::js_objects::{
    JSAPIObjectWithEmbedderSlots, JSAccessorPropertyDescriptor, JSApiObject, JSArrayIteratorPrototype,
    JSAsyncFromSyncIterator, JSContextExtensionObject, JSCustomElementsObject, JSDataPropertyDescriptor, JSDate,
    JSError, JSExternalObject, JSGlobalObject, JSGlobalProxy, JSInternalPrototypeBase, JSIteratorPrototype,
    JSIteratorResult, JSLastDummyApiObject, JSMapIteratorPrototype, JSMessageObject, JSObject, JSObjectExact,
    JSObjectPrototype, JSObjectWithEmbedderSlots, JSPrimitiveWrapper, JSPromisePrototype, JSPromiseWithResolversResult,
    JSReceiver, JSRegExpPrototype, JSSetIteratorPrototype, JSSetPrototype, JSSpecialApiObject, JSSpecialObject,
    JSStringIterator, JSStringIteratorPrototype, JSTypedArrayPrototype, JSUint8ArraySetFromResult,
    JSValidIteratorWrapper,
};
use crate::src::objects::js_plural_rules::JSPluralRules;
use crate::src::objects::js_promise::{JSPromise, JSPromiseConstructor};
use crate::src::objects::js_proxy::{JSProxy, JSProxyRevocableResult};
use crate::src::objects::js_raw_json::JSRawJson;
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, JSRegExp, JSRegExpConstructor, JSRegExpResult, JSRegExpResultIndices,
    JSRegExpResultWithIndices, RegExpData, RegExpDataWrapper,
};
use crate::src::objects::js_regexp_string_iterator::JSRegExpStringIterator;
use crate::src::objects::js_relative_time_format::JSRelativeTimeFormat;
use crate::src::objects::js_segment_iterator::{JSSegmentDataObject, JSSegmentDataObjectWithIsWordLike, JSSegmentIterator};
use crate::src::objects::js_segmenter::JSSegmenter;
use crate::src::objects::js_segments::JSSegments;
use crate::src::objects::js_shadow_realm::JSShadowRealm;
use crate::src::objects::js_temporal_objects::{
    JSTemporalDuration, JSTemporalInstant, JSTemporalPlainDate, JSTemporalPlainDateTime, JSTemporalPlainMonthDay,
    JSTemporalPlainTime, JSTemporalPlainYearMonth, JSTemporalZonedDateTime,
};
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSWeakRef, WeakCell};
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ClassBoilerplate, ObjectBoilerplateDescription, PrototypeSharedClosureInfo,
    RegExpBoilerplateDescription,
};
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::map::{ExtendedMap, Map, NormalizedMapCache};
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::microtask::{AsyncResumeTask, CallableTask, CallbackTask, Microtask};
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace, Module, ScriptOrModule};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::oddball::{Boolean, False, Null, Oddball, True, Undefined};
use crate::src::objects::ordered_hash_table::{
    OrderedHashMap, OrderedHashSet, OrderedNameDictionary, SmallOrderedHashMap, SmallOrderedHashSet,
    SmallOrderedHashTable, SmallOrderedNameDictionary,
};
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::promise::{
    PromiseCapability, PromiseFulfillReactionJobTask, PromiseReaction, PromiseReactionJobTask,
    PromiseRejectReactionJobTask, PromiseResolveThenableJobTask,
};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject;
use crate::src::objects::prototype_info::{PrototypeInfo, PrototypeUsers};
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{
    InterpreterData, OnHeapBasicBlockProfilerData, PreparseData, SharedFunctionInfo, SharedFunctionInfoWrapper,
    UncompiledData, UncompiledDataWithPreparseData, UncompiledDataWithPreparseDataAndJob,
    UncompiledDataWithoutPreparseData, UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::sort_state::SortState;
use crate::src::objects::source_text_module::{
    ModuleRequest, SourceTextModule, SourceTextModuleInfo, SourceTextModuleInfoEntry,
};
use crate::src::objects::string::{
    ConsString, ExternalOneByteString, ExternalString, ExternalTwoByteString, InternalizedString, SeqOneByteString,
    SeqString, SeqTwoByteString, SlicedString, String, ThinString, UncachedExternalString,
};
use crate::src::objects::string_set::StringSet;
use crate::src::objects::struct_::{AccessorPair, ClassPositions, ForInEnumeratorHolder, Struct, Tuple2};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::templates::{
    DictionaryTemplateInfo, FunctionTemplateInfo, FunctionTemplateRareData, ObjectTemplateInfo, TemplateInfo,
    TemplateInfoWithProperties,
};
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::turbofan_types::{
    TurbofanBitsetType, TurbofanHeapConstantType, TurbofanOtherNumberConstantType, TurbofanRangeType, TurbofanType,
    TurbofanUnionType,
};
use crate::src::objects::turboshaft_types::{
    TurboshaftFloat64RangeType, TurboshaftFloat64SetType, TurboshaftFloat64Type, TurboshaftType,
    TurboshaftWord32RangeType, TurboshaftWord32SetType, TurboshaftWord32Type, TurboshaftWord64RangeType,
    TurboshaftWord64SetType, TurboshaftWord64Type,
};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCapiFunction, WasmCapiFunctionData, WasmContinuationObject, WasmCustomMap, WasmCustomMapWrapper,
    WasmDispatchTable, WasmDispatchTableForImports, WasmExceptionPackage, WasmExceptionTag, WasmExportedFunction,
    WasmExportedFunctionData, WasmExternalFunction, WasmFastApiCallData, WasmFuncRef, WasmFunctionData,
    WasmGlobalObject, WasmImportData, WasmInstanceObject, WasmInternalFunction, WasmMemoryObject, WasmModuleObject,
    WasmNull, WasmObject, WasmResumeData, WasmStackObject, WasmStringViewIter, WasmStruct, WasmSuspenderObject,
    WasmSuspendingObject, WasmTableObject, WasmTagObject, WasmTrustedInstanceData, WasmTypeInfo,
};
use rt::offset_of;

// Writes what tools/metagen/metagen.py writes, from the types of the heap
// objects themselves and not from their declarations in C++: layouts.json,
// which Torque reads, and instance-types.h, also as a source file of Rust,
// instance_types_of_classes.rs. Usage: metagen FOLDER

/// Only Rust has these. C++ can't ask a class for its private fields.
pub unsafe fn heap_object_layouts() -> *const i8 {
    let config = [
        ("tagged_size", size_of::<u32>()),
        ("pointer_size", size_of::<usize>()),
        ("external_pointer_size", size_of::<u32>()),
        ("cpp_heap_pointer_size", size_of::<u32>()),
        ("trusted_pointer_size", size_of::<u32>()),
    ];
    let (classes, mut values) = (all_classes(), Vec::new());
    add_below("", &classes, &mut values);
    assert!(values.len() == classes.len(), "a class has a base that isn't in the table");
    let document = Value::Object(vec![
        ("schema_version", Value::Number(1)),
        ("config", Value::Object(config.into_iter().map(|(name, size)| (name, Value::Number(size))).collect())),
        ("classes", Value::List(values)),
    ]);
    let mut to = StdString::new();
    print(&document, 0, &mut to);
    to.push('\n');
    for_cpp(to)
}

pub unsafe fn heap_object_instance_types() -> *const i8 {
    let tree = Tree::new();
    let mut to = StdString::from(
        "\
// This file is automatically generated by tools/metagen/metagen.py.
// Do not edit manually.

#ifndef V8_GEN_METAGEN_INSTANCE_TYPES_H_
#define V8_GEN_METAGEN_INSTANCE_TYPES_H_

// Instance types for all classes except for those that use InstanceType as flags.
#define TORQUE_ASSIGNED_INSTANCE_TYPES(V) \\
",
    );
    // `write`: one line of a list macro.
    let write = |to: &mut StdString, depth: usize, words: &[&str]| {
        for _ in 0..=depth {
            to.push_str("  ");
        }
        to.push_str("V(");
        for (i, it) in words.iter().enumerate() {
            if i > 0 {
                to.push_str(", ");
            }
            to.push_str(it);
        }
        to.push_str(") \\\n");
    };
    let end = |to: &mut StdString, next: &str| {
        to.truncate(to.trim_end_matches('\n').len());
        to.push('\n');
        to.push_str(next);
    };

    let assigned = core::cell::RefCell::new(StdString::new());
    let (mut list, mut single, mut multiple, mut range, mut dispatch) =
        (StdString::new(), StdString::new(), StdString::new(), StdString::new(), StdString::new());
    tree.walk(
        0,
        0,
        &mut |it, depth| {
            let name = type_name(it.name);
            let mut assigned = assigned.borrow_mut();
            write(&mut assigned, depth, &[&(StdString::from("FIRST_") + &name), &it.start.to_string()]);
            if it.num_own_values != 1 {
                return;
            }
            write(&mut assigned, depth + (it.num_values > 1) as usize, &[&name, &it.value.to_string()]);
            write(&mut list, 0, &[&name]);
            if !it.is("no_checker") {
                write(if it.num_values == 1 { &mut single } else { &mut multiple }, 0, &[it.name, &name]);
            }
            if it.is("dispatch") {
                write(&mut dispatch, 0, &[it.name, &name]);
            }
        },
        &mut |it, depth| {
            let name = type_name(it.name);
            let (first, last) = (StdString::from("FIRST_") + &name, StdString::from("LAST_") + &name);
            if it.num_own_values <= 1 {
                write(&mut assigned.borrow_mut(), depth, &[&last, &it.end.to_string()]);
            }
            if it.num_values > 1 && depth > 0 && !it.is("no_checker") {
                write(&mut range, 0, &[it.name, &first, &last]);
            }
        },
    );

    to.push_str(&assigned.into_inner());
    end(
        &mut to,
        "
// Instance types for all classes except for those that use
// InstanceType as flags.
#define TORQUE_ASSIGNED_INSTANCE_TYPE_LIST(V) \\
",
    );
    to.push_str(&list);
    end(
        &mut to,
        "
// Pairs of (ClassName, INSTANCE_TYPE) for classes whose instance
// type is unique to them (no subclasses share it).
#define INSTANCE_TYPE_LIST_SINGLE(V) \\
",
    );
    to.push_str(&single);
    end(
        &mut to,
        "
// Pairs of (ClassName, INSTANCE_TYPE) for classes that have their
// own instance type and whose subclasses share that instance type
// (e.g. JSObject owns JS_OBJECT_TYPE; concrete leaves with the
// same IT are entered via INSTANCE_TYPE_LIST_SINGLE).
#define INSTANCE_TYPE_LIST_MULTIPLE(V) \\
",
    );
    to.push_str(&multiple);
    end(
        &mut to,
        "
// Triples of (ClassName, FIRST_TYPE, LAST_TYPE) for classes that
// span a contiguous range of instance types (typically abstract
// intermediates whose concrete subclasses get their own ITs).
#define INSTANCE_TYPE_LIST_RANGE(V) \\
",
    );
    to.push_str(&range);
    end(
        &mut to,
        "
// Pairs of (ClassName, INSTANCE_TYPE) for the HeapObject
// diagnostic dispatch: the switches in HeapObject::HeapObjectPrint
// (objects-printer.cc) and HeapObject::HeapObjectVerify
// (objects-debug.cc). Included iff the class has its own
// instance-type value, declares both Name##Print and
// Name##Verify, and does not carry V8_IT_NO_AUTO_DISPATCH
// (hand-written dispatch cases).
#define HEAP_OBJECT_DIAGNOSTIC_DISPATCH_LIST(V) \\
",
    );
    to.push_str(&dispatch);
    end(
        &mut to,
        "
#endif  // V8_GEN_METAGEN_INSTANCE_TYPES_H_
",
    );
    for_cpp(to)
}

/// The numbers alone, as port/modules/instance_types_of_classes.rs has them.
pub unsafe fn heap_object_instance_types_in_rust() -> *const i8 {
    let to = core::cell::RefCell::new(StdString::from("\
//! The instance types of the classes of heap objects, by inheritance. metagen gives them their numbers and writes this file. Its table is in
//! `src/objects/metagen.rs`.

"));
    let write = |name: &str, value: i32| {
        let mut to = to.borrow_mut();
        for it in ["pub const ", name, ": u16 = ", &value.to_string(), ";\n"] {
            to.push_str(it);
        }
    };
    Tree::new().walk(
        0,
        0,
        &mut |it, _| {
            let name = type_name(it.name);
            write(&(StdString::from("FIRST_") + &name), it.start);
            if it.num_own_values == 1 {
                write(&name, it.value);
            }
        },
        &mut |it, _| {
            if it.num_own_values <= 1 {
                write(&(StdString::from("LAST_") + &type_name(it.name)), it.end);
            }
        },
    );
    for_cpp(to.into_inner())
}

pub unsafe fn main_(argc: i32, argv: *mut *const i8) -> i32 {
    if argc != 2 {
        print_str(print_str(print_str(cerr.p(), c"Usage: ".as_ptr()), *argv.add(0)), c" <output folder>\n".as_ptr());
        return 1;
    }
    rt::object!(
        basic_string<i8>,
        folder = <basic_string<i8>>::construct_with_s(*argv.add(1), rt::zeroed!(allocator<i8>))
    );
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_ofstream);
        basic_ofstream::construct_with_s_string(
            t_2.p(),
            {
                add_str_string(t.p(), folder, c"/layouts.json".as_ptr());
                t.live()
            },
            ios_base::OUT,
        );
        shl_2::<basic_ofstream, *const i8, CharTraitsI8>(t_2.live(), heap_object_layouts());
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_ofstream);
        basic_ofstream::construct_with_s_string(
            t_2.p(),
            {
                add_str_string(t.p(), folder, c"/instance-types.h".as_ptr());
                t.live()
            },
            ios_base::OUT,
        );
        shl_2::<basic_ofstream, *const i8, CharTraitsI8>(t_2.live(), heap_object_instance_types());
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_ofstream);
        basic_ofstream::construct_with_s_string(
            t_2.p(),
            {
                add_str_string(t.p(), folder, c"/instance_types_of_classes.rs".as_ptr());
                t.live()
            },
            ios_base::OUT,
        );
        shl_2::<basic_ofstream, *const i8, CharTraitsI8>(t_2.live(), heap_object_instance_types_in_rust());
    }
    0
}

/// V8 has a `String` too.
type StdString = std::string::String;

/// A field, or the elements behind all fields.
struct Field {
    name: &'static str,
    offset: usize,
    /// Of an array's elements together.
    size: usize,
    /// The type in C++'s words, with `[2]` if it's an array.
    kind: &'static str,
    /// A type that says how it's stored, if `kind` doesn't.
    meaning: &'static str,
    /// What C++ writes as `V8_TQ_..` in front of a field, each with a `;` behind it.
    notes: &'static str,
}

struct Class {
    name: &'static str,
    base: &'static str,
    base_size: usize,
    size: usize,
    alignment: usize,
    fields: Vec<Field>,
    tail: Option<Field>,
    notes: &'static str,
    /// How it takes part in the instance types: `abstract` has none, `reuse_parent` has that of its base, `value=N` is fixed, `flag_bits=N` are free for its
    /// subclasses, `first` and `last` lie at the ends of the base's range, `under=CLASS` has another base there. `no_type`: not at all.
    /// `no_checker`: its `IsX` is written by hand. `dispatch`: its Print and Verify are called by the instance type.
    marks: &'static str,
}

fn size_of_field<C, F>(unused_: fn(*const C) -> *const F) -> usize { size_of::<F>() }

fn size_of_element<C, F>(unused_: fn(*const C) -> *const [F; 0]) -> usize { size_of::<F>() }

/// The name at the end of a path.
fn last_name(path: &'static str) -> &'static str {
    path.rsplit(|it: char| !it.is_alphanumeric() && it != '_').next().unwrap()
}

/// V8's `String` isn't Rust's, and is called `String_` here.
fn class_name(path: &'static str) -> &'static str { last_name(path).trim_end_matches('_') }

/// C++'s name of a field: in objects all end in `_`, and one has a capital letter.
fn field_name(name: &'static str) -> &'static str {
    match last_name(name).trim_end_matches("_bytes").trim_end_matches('_') {
        "numbering_system" => "numberingSystem_",
        it => StdString::leak(format!("{it}_")),
    }
}

/// `class!(NAME, BASE, "MARKS" # "NOTE", { field_: "TYPE" = "MEANING" # "NOTE", [.elements_]: .. })`. What isn't aligned in the class is
/// an array of bytes in Rust, such as `field__bytes`, and `[.elements__bytes as TYPE]` says of what.
macro_rules! class {
    ($class:path, $base:ty, $marks:literal $(# $class_note:literal)*, {
        $($($field:ident).+: $kind:literal $(= $meaning:literal)? $(# $note:literal)*,)*
        $([.$tail:ident $(as $element:ty)?]: $tail_kind:literal $(= $tail_meaning:literal)? $(# $tail_note:literal)*,)?
    }) => {{
        let mut fields = Vec::new();
        $(fields.push(crate::src::objects::metagen::Field {
            name: crate::src::objects::metagen::field_name(stringify!($($field).+)), offset: core::mem::offset_of!($class, $($field).+),
            size: crate::src::objects::metagen::size_of_field(|it: *const $class| unsafe { &raw const (*it).$($field).+ }),
            kind: $kind, meaning: concat!($($meaning)?), notes: concat!($($note, ";",)*),
        });)*
        let mut tail = None;
        $(tail = Some(crate::src::objects::metagen::Field {
            name: crate::src::objects::metagen::field_name(stringify!($tail)), offset: core::mem::offset_of!($class, $tail),
            size: [$(size_of::<$element>(),)? crate::src::objects::metagen::size_of_element(|it: *const $class| unsafe { &raw const (*it).$tail })][0],
            kind: $tail_kind, meaning: concat!($($tail_meaning)?), notes: concat!($($tail_note, ";",)*),
        });)?
        crate::src::objects::metagen::Class {
            name: crate::src::objects::metagen::class_name(stringify!($class)), base: crate::src::objects::metagen::class_name(stringify!($base)), base_size: size_of::<$base>(), size: size_of::<$class>(), alignment: align_of::<$class>(),
            fields, tail, notes: concat!($($class_note, ";",)*), marks: $marks,
        }
    }};
}
pub(crate) use class;

enum Value {
    Null,
    Bool(bool),
    Number(usize),
    Text(StdString),
    List(Vec<Value>),
    Object(Vec<(&'static str, Value)>),
}

fn text(it: &str) -> Value { Value::Text(StdString::from(it)) }

/// As Python's `json.dumps(value, indent=1)`.
fn print(value: &Value, depth: usize, to: &mut StdString) {
    fn line(depth: usize, to: &mut StdString) {
        to.push('\n');
        for _ in 0..depth {
            to.push(' ');
        }
    }
    match value {
        Value::Null => to.push_str("null"),
        Value::Bool(it) => to.push_str(if *it { "true" } else { "false" }),
        Value::Number(it) => to.push_str(&it.to_string()),
        Value::Text(it) => {
            assert!(!it.contains(['"', '\\']));
            to.push('"');
            to.push_str(it);
            to.push('"');
        }
        Value::List(items) => {
            to.push('[');
            for (i, it) in items.iter().enumerate() {
                if i > 0 {
                    to.push(',');
                }
                line(depth + 1, to);
                print(it, depth + 1, to);
            }
            if !items.is_empty() {
                line(depth, to);
            }
            to.push(']');
        }
        Value::Object(items) => {
            to.push('{');
            for (i, (key, it)) in items.iter().enumerate() {
                to.push_str(if i > 0 { "," } else { "" });
                line(depth + 1, to);
                to.push('"');
                to.push_str(key);
                to.push_str("\": ");
                print(it, depth + 1, to);
            }
            line(depth, to);
            to.push('}');
        }
    }
}

/// `Name<A, B<C>>`: the name, and the arguments.
fn parts(kind: &str) -> (&str, Vec<&str>) {
    let Some(open) = kind.find('<') else { return (kind, Vec::new()) };
    let inside = &kind[open + 1..kind.len() - 1];
    let (mut found, mut begin, mut depth) = (Vec::new(), 0, 0);
    for (at, it) in inside.char_indices() {
        match it {
            '<' => depth += 1,
            '>' => depth -= 1,
            ',' if depth == 0 => {
                found.push(inside[begin..at].trim());
                begin = at + 1;
            }
            _ => {}
        }
    }
    found.push(inside[begin..].trim());
    (&kind[..open], found)
}

fn type_value(kind: &str) -> Value {
    let (name, arguments) = parts(kind);
    let arguments = Value::List(arguments.into_iter().map(type_value).collect());
    if name == "UnionOf" || name == "Union" {
        return Value::Object(vec![("kind", text("union")), ("members", arguments)]);
    }
    let mut spaces: Vec<&str> = name.split("::").collect();
    let mut found = vec![("kind", text("name")), ("name", text(spaces.pop().unwrap()))];
    if !spaces.is_empty() {
        found.push(("namespaces", Value::List(spaces.into_iter().map(text).collect())));
    }
    if matches!(&arguments, Value::List(items) if !items.is_empty()) {
        found.push(("args", arguments));
    }
    Value::Object(found)
}

fn width_and_sign(kind: &str) -> Option<(usize, bool)> {
    Some(match kind {
        "int8_t" | "char" => (1, true),
        "uint8_t" => (1, false),
        "int16_t" => (2, true),
        "uint16_t" => (2, false),
        "int32_t" => (4, true),
        "uint32_t" | "std::atomic_uint32_t" => (4, false),
        _ => return None,
    })
}

fn storage(field: &Field, size: usize) -> Value {
    let mut kind = if field.meaning.is_empty() { field.kind.split('[').next().unwrap() } else { field.meaning };
    kind = kind.strip_prefix("const ").unwrap_or(kind);
    if let Some(inside) = kind.strip_prefix("std::atomic<") {
        kind = &inside[..inside.len() - 1];
    }

    // `Class::Flags {Name: type offset count, ..}`
    if let Some((name, bits)) = kind.split_once(" {") {
        let is_smi = field.kind.contains("SmiBitFieldMember<");
        let mut found = vec![("kind", text(if is_smi { "smi_bitfield" } else { "bitfield" })), ("name", text(name))];
        if !is_smi {
            found.push(("width", Value::Number(size)));
        }
        let bits = bits.trim_end_matches('}').split(", ").map(|it| {
            let (name, rest) = it.split_once(": ").unwrap();
            let words: Vec<&str> = rest.split(' ').collect();
            Value::Object(vec![
                ("cpp_name", text(name)),
                ("type", text(words[0])),
                ("offset", Value::Number(words[1].parse().unwrap())),
                ("num_bits", Value::Number(words[2].parse().unwrap())),
            ])
        });
        found.push(("bits", Value::List(bits.collect())));
        return Value::Object(found);
    }
    if let Some((name, kind)) = kind.strip_prefix("enum ").and_then(|it| it.split_once(": ")) {
        let (width, is_signed) = width_and_sign(kind).unwrap();
        return Value::Object(vec![
            ("kind", text("enum")),
            ("name", text(name)),
            ("width", Value::Number(width)),
            ("signed", Value::Bool(is_signed)),
        ]);
    }
    if let Some(name) = kind.strip_prefix("struct ") {
        return Value::Object(vec![("kind", text("struct")), ("name", text(name)), ("width", Value::Number(size))]);
    }
    if let Some((width, is_signed)) = width_and_sign(kind) {
        return Value::Object(vec![
            ("kind", text("int")),
            ("width", Value::Number(width)),
            ("signed", Value::Bool(is_signed)),
        ]);
    }

    let (name, arguments) = parts(kind);
    Value::Object(match name {
        "TaggedMember" => vec![("kind", text("tagged")), ("arg", type_value(arguments[0]))],
        "ProtectedTaggedMember" => vec![("kind", text("protected_tagged")), ("arg", type_value(arguments[0]))],
        "TrustedPointerMember" => {
            vec![("kind", text("trusted_pointer")), ("arg", type_value(arguments[0])), ("tag", text(arguments[1]))]
        }
        "CodePointerMember" => vec![
            ("kind", text("trusted_pointer")),
            ("arg", type_value("Code")),
            ("tag", text("kCodeTrustedPointerTag")),
        ],
        "TrustedPointerHandle" => vec![("kind", text("trusted_pointer"))],
        "ExternalPointerMember" => vec![("kind", text("external_pointer")), ("tag", text(arguments[0]))],
        "CppHeapPointerMember" => vec![("kind", text("cpp_heap_pointer"))],
        "UnalignedValueMember" => vec![("kind", text("unaligned")), ("arg", type_value(arguments[0]))],
        "UnalignedDoubleMember" => vec![("kind", text("unaligned")), ("arg", type_value("double"))],
        "JSDispatchHandleMember" => vec![("kind", text("js_dispatch_handle"))],
        "Address" => vec![
            ("kind", text("int")),
            ("width", Value::Number(size_of::<usize>())),
            ("signed", Value::Bool(false)),
            ("pointer_width_alias", text("Address")),
        ],
        _ => panic!("no storage is called {}, in {}", name, field.name),
    })
}

/// `NAME(objects);CONST;`
fn notes(list: &'static str, to: &mut Vec<(&'static str, Value)>) {
    if list.is_empty() {
        return;
    }
    let found = list.trim_end_matches(';').split(';').map(|it| {
        let (name, argument) =
            it.split_once('(').map_or((it, None), |(name, rest)| (name, Some(&rest[..rest.len() - 1])));
        let mut note = vec![("name", Value::Text(StdString::from("V8_TQ_") + name))];
        if let Some(it) = argument {
            note.push(("arg", text(it)));
        }
        Value::Object(note)
    });
    to.push(("annotations", Value::List(found.collect())));
}

fn full_name(class: &str) -> Value {
    if class.is_empty() { Value::Null } else { Value::Text(StdString::from("v8::internal::") + class) }
}

fn class_value(class: &Class) -> Value {
    let mut end = class.base_size;
    let mut fields = Vec::new();
    for it in &class.fields {
        assert!(
            it.offset == end,
            "{}::{} is at {}, and what stands before it ends at {}",
            class.name,
            it.name,
            it.offset,
            end
        );
        end += it.size;
        let (kind, count) = it
            .kind
            .split_once('[')
            .map_or((it.kind, None), |(kind, count)| (kind, Some(count[..count.len() - 1].parse::<usize>().unwrap())));
        let count = count.filter(|it| *it > 0);
        let mut found = vec![
            ("cpp_name", text(it.name)),
            ("cpp_type", text(kind)),
            ("offset", Value::Number(it.offset)),
            ("size", Value::Number(it.size)),
            ("storage", storage(it, it.size / count.unwrap_or(1))),
        ];
        if let Some(count) = count {
            found.push(("array_extent", Value::Number(count)));
        }
        notes(it.notes, &mut found);
        fields.push(Value::Object(found));
    }
    assert!(end == class.size, "the fields of {} end at {}, and it has {} bytes", class.name, end, class.size);
    let mut found = vec![
        ("cpp_name", full_name(class.name)),
        ("base", full_name(class.base)),
        ("base_size", Value::Number(class.base_size)),
        ("size", Value::Number(class.size)),
        ("alignment", Value::Number(class.alignment)),
        ("fields", Value::List(fields)),
    ];
    notes(class.notes, &mut found);
    if let Some(it) = &class.tail {
        assert!(
            it.offset == class.size,
            "the elements of {} are at {}, and not behind its fields",
            class.name,
            it.offset
        );
        let mut tail = vec![
            ("cpp_name", text(it.name)),
            ("cpp_element_type", text(it.kind)),
            ("offset", Value::Number(it.offset)),
            ("element_size", Value::Number(it.size)),
            ("element_storage", storage(it, it.size)),
        ];
        notes(it.notes, &mut tail);
        found.push(("tail", Value::Object(tail)));
    }
    Value::Object(found)
}

/// Each class in front of its subclasses, and those of one base by their names.
fn add_below(base: &str, classes: &[Class], to: &mut Vec<Value>) {
    let mut found: Vec<&Class> = classes.iter().filter(|it| it.base == base).collect();
    found.sort_by_key(|it| it.name);
    for it in found {
        to.push(class_value(it));
        add_below(it.name, classes, to);
    }
}

fn for_cpp(mut it: StdString) -> *const i8 {
    it.push('\0');
    Box::leak(Box::new(it)).as_ptr().cast()
}

/// A class with its instance types: `start` to `end` are those of itself and all its subclasses. This is src/torque/instance-type-generator.cc.
struct Node {
    name: &'static str,
    marks: &'static str,
    children: Vec<usize>,
    start: i32,
    end: i32,
    value: i32,
    num_values: i32,
    num_own_values: i32,
}

impl Node {
    fn is(&self, mark: &str) -> bool { self.marks.split(' ').any(|it| it == mark) }

    fn mark(&self, name: &str) -> Option<&'static str> {
        self.marks.split(' ').find_map(|it| it.strip_prefix(name)?.strip_prefix('='))
    }

    fn number(&self, name: &str) -> Option<i32> { self.mark(name).map(|it| it.parse().unwrap()) }
}

struct Tree {
    nodes: Vec<Node>,
}

impl Tree {
    /// The root is the first node.
    fn new() -> Self {
        let mut nodes = Vec::new();
        let mut bases = Vec::new();
        let mut add = |name, base, marks| {
            let node = Node {
                name,
                marks,
                children: Vec::new(),
                start: i32::MAX,
                end: i32::MIN,
                value: -1,
                num_values: 0,
                num_own_values: 0,
            };
            bases.push(node.mark("under").unwrap_or(base));
            nodes.push(node);
        };
        for it in all_classes() {
            if it.marks != "no_type" {
                add(it.name, it.base, it.marks);
            }
        }
        for (name, base, marks) in TEMPLATES {
            add(name, base, marks);
        }
        for i in 1..nodes.len() {
            let base = nodes.iter().position(|it: &Node| it.name == bases[i]).expect("a base without a type");
            nodes[base].children.push(i);
        }
        let mut tree = Tree { nodes };
        tree.propagate(0);
        tree.solve(0, 0, &mut Vec::new());
        tree
    }

    /// What the subclasses need, and then the class itself.
    fn propagate(&mut self, at: usize) {
        for i in 0..self.nodes[at].children.len() {
            let child = self.nodes[at].children[i];
            self.propagate(child);
            let (start, end, num_values) =
                (self.nodes[child].start, self.nodes[child].end, self.nodes[child].num_values);
            let node = &mut self.nodes[at];
            (node.start, node.end) = (node.start.min(start), node.end.max(end));
            node.num_values += num_values;
        }
        let node = &mut self.nodes[at];
        if !node.is("abstract") && !node.is("reuse_parent") {
            node.num_own_values = 1;
        }
        node.num_values += node.num_own_values;
        if let Some(bits) = node.number("flag_bits") {
            node.children.clear();
            node.num_values = 1 << bits;
            node.num_own_values = node.num_values;
            (node.start, node.end) = (0, node.num_values - 1);
        }
        if let Some(value) = node.number("value") {
            assert!(node.num_own_values == 1, "{} has a fixed instance type and is abstract", node.name);
            node.value = value;
            (node.start, node.end) = (node.start.min(value), node.end.max(value));
        }
    }

    fn select_own_values(&mut self, at: usize, start_value: i32) -> i32 {
        let node = &mut self.nodes[at];
        if node.value == -1 {
            node.value = start_value;
        }
        assert!(node.value >= start_value, "the instance type {} of {} is taken", node.value, node.name);
        node.value + node.num_own_values
    }

    /// Gives numbers from `start_value` on, and returns the next free one. `found` gets the classes that have any.
    fn solve(&mut self, at: usize, mut start_value: i32, found: &mut Vec<usize>) -> i32 {
        assert!(
            self.nodes[at].start >= start_value,
            "the instance type {} of {} is taken",
            self.nodes[at].start,
            self.nodes[at].name
        );
        let (mut lowest, mut highest, mut constrained, mut unconstrained) = (None, None, Vec::new(), Vec::new());
        for child in core::mem::take(&mut self.nodes[at].children) {
            let it = &self.nodes[child];
            if it.is("last") {
                assert!(
                    highest.replace(child).is_none(),
                    "{} has two subclasses that are its last",
                    self.nodes[at].name
                );
            } else if it.is("first") {
                assert!(
                    lowest.replace(child).is_none(),
                    "{} has two subclasses that are its first",
                    self.nodes[at].name
                );
            } else if it.start > it.end {
                unconstrained.push(child);
            } else {
                constrained.push(child);
            }
        }
        constrained.sort_by_key(|it| self.nodes[*it].start);
        // The largest first.
        unconstrained.sort_by(|a, b| {
            let (a, b) = (&self.nodes[*a], &self.nodes[*b]);
            b.num_values.cmp(&a.num_values).then(a.name.cmp(b.name))
        });

        let mut children = Vec::new();
        let mut is_own_open = self.nodes[at].num_own_values > 0;
        if let Some(it) = lowest {
            start_value = self.solve(it, start_value, &mut children);
        }
        for fixed in constrained {
            let limit = self.nodes[fixed].start;
            let (value, count) = (self.nodes[at].value, self.nodes[at].num_own_values);
            if is_own_open && if value != -1 { value < limit } else { start_value + count <= limit } {
                start_value = self.select_own_values(at, start_value);
                is_own_open = false;
            }
            for it in core::mem::take(&mut unconstrained) {
                if self.nodes[it].num_values + start_value <= limit {
                    start_value = self.solve(it, start_value, &mut children);
                } else {
                    unconstrained.push(it);
                }
            }
            start_value = self.solve(fixed, start_value, &mut children);
        }
        if is_own_open {
            start_value = self.select_own_values(at, start_value);
        }
        for it in unconstrained {
            start_value = self.solve(it, start_value, &mut children);
        }
        if let Some(it) = highest {
            start_value = self.solve(it, start_value, &mut children);
        }

        let start = children.first().map_or(start_value, |it| self.nodes[*it].start);
        let node = &mut self.nodes[at];
        node.children = children;
        node.end = start_value - 1;
        node.start = if node.value != -1 { start.min(node.value) } else { start };
        node.num_values = node.end - node.start + 1;
        if node.num_values > 0 {
            found.push(at);
        }
        start_value
    }

    /// Calls `visit` for each class in front of its subclasses, with how deep it lies, and `leave` behind them.
    fn walk(&self, at: usize, depth: usize, visit: &mut dyn FnMut(&Node, usize), leave: &mut dyn FnMut(&Node, usize)) {
        let node = &self.nodes[at];
        visit(node, depth);
        for it in &node.children {
            self.walk(*it, depth + (node.num_values > 1) as usize, visit, leave);
        }
        leave(node, depth);
    }
}

/// `JSArrayBuffer` is `JS_ARRAY_BUFFER_TYPE`.
fn type_name(class: &str) -> StdString {
    let mut name = StdString::new();
    let behind_js = class.find("JS").map(|it| it + 2);
    let mut was_small = false;
    for (i, it) in class.char_indices() {
        if was_small && it.is_ascii_uppercase() || Some(i) == behind_js {
            name.push('_');
        }
        name.push(it.to_ascii_uppercase());
        was_small = it.is_ascii_lowercase() || it.is_ascii_digit();
    }
    name.push_str("_TYPE");
    name
}

/// Class templates with subclasses that have an instance type: name, base, marks.
const TEMPLATES: &[(&str, &str, &str)] = &[
    ("HashTable", "FixedArray", ""),
    ("ObjectMultiHashTableBase", "HashTable", "reuse_parent"),
    ("PodArray", "ByteArray", "reuse_parent"),
    ("TrustedPodArray", "TrustedByteArray", "reuse_parent"),
    ("CppGCManaged", "CppGCManagedBase", "reuse_parent"),
    ("Managed", "Foreign", "reuse_parent"),
    ("TrustedManaged", "TrustedForeign", "reuse_parent"),
    ("LookupTable", "ByteArray", "reuse_parent"),
];

fn all_classes() -> Vec<Class> {
    vec![
        class!(HeapObject, (), "abstract", {
            map: "TaggedMember<Map>" # "CONST",
        }),
        class!(AbstractCode, HeapObject, "no_type", {}),
        class!(AccessorInfo, HeapObject, "dispatch", {
            data: "TaggedMember<Object>",
            name: "TaggedMember<Name>",
            getter: "ExternalPointerMember<kAccessorInfoGetterTag>",
            setter: "ExternalPointerMember<kAccessorInfoSetterTag>",
            flags: "Flags" = "AccessorInfo::Flags {IsSloppyBit: bool 0 1, ReplaceOnAccessBit: bool 1 1, GetterSideEffectTypeBits: SideEffectType 2 2, \
                SetterSideEffectTypeBits: SideEffectType 4 2, InitialAttributesBits: PropertyAttributes 6 3}",
        }),
        class!(AllocationSite, HeapObject, "", {
            transition_info_or_boilerplate: "TaggedMember<UnionOf<Smi, JSObject>>",
            nested_site: "TaggedMember<UnionOf<Smi, AllocationSite>>",
            dependent_code: "TaggedMember<DependentCode>",
        }),
        class!(ArrayList, HeapObject, "dispatch" # "TAIL_LENGTH(capacity)", {
            capacity: "uint32_t" # "CONST",
            length: "uint32_t",
            [.flexible_array_member_data]: "TaggedMember<Object>" # "NAME(objects)",
        }),
        class!(Cell, HeapObject, "dispatch", {
            maybe_value: "TaggedMember<MaybeObject>",
        }),
        class!(Context, HeapObject, "abstract" # "TAIL_LENGTH(length)", {
            length: "TaggedMember<Smi>" # "CONST",
            [.flexible_array_member_data]: "TaggedMember<Object>" # "NAME(elements)",
        }),
        class!(AwaitContext, Context, "", {}),
        class!(BlockContext, Context, "", {}),
        class!(CatchContext, Context, "", {}),
        class!(DebugEvaluateContext, Context, "", {}),
        class!(EvalContext, Context, "", {}),
        class!(FunctionContext, Context, "", {}),
        class!(ModuleContext, Context, "", {}),
        class!(NativeContext, Context, "", {}),
        class!(ScriptContext, Context, "", {}),
        class!(WithContext, Context, "", {}),
        class!(ContextCell, HeapObject, "dispatch", {
            tagged_value: "TaggedMember<JSAny>",
            dependent_code: "TaggedMember<DependentCode>",
            state: "std::atomic<State>" = "enum State: int32_t" # "TYPE(int32)",
            double_value: "UnalignedDoubleMember",
        }),
        class!(CoverageInfo, HeapObject, "dispatch" # "TAIL_LENGTH(slot_count)", {
            slot_count: "const int32_t" # "CONST",
            [.flexible_array_member_data]: "CoverageInfoSlot" = "struct CoverageInfoSlot" # "NAME(slots)",
        }),
        class!(CppGCManagedBase, HeapObject, "dispatch", {
            cpp_gc_wrapper: "CppHeapPointerMember",
        }),
        class!(CppHeapExternalObject, HeapObject, "dispatch", {
            cpp_heap_wrappable: "CppHeapPointerMember",
        }),
        class!(DescriptorArray, HeapObject, "dispatch" # "TAIL_LENGTH(number_of_all_descriptors)", {
            number_of_all_descriptors: "std::atomic<uint16_t>" # "CONST",
            number_of_descriptors: "std::atomic<uint16_t>",
            flags: "std::atomic<Flags>" = "DescriptorArray::Flags {FastIterableBits: DescriptorArray::FastIterableState 0 2}",
            enum_cache: "TaggedMember<EnumCache>",
            [.flexible_array_member_data]: "Entry" = "struct Entry" # "NAME(entries)" # "TYPE(DescriptorEntry)",
        }),
        class!(DoubleStringCache, HeapObject, "", {
            capacity: "uint32_t",
            [.flexible_array_member_data]: "Entry" = "struct Entry" # "NAME(entries)",
        }),
        class!(EmbedderDataArray, HeapObject, "dispatch" # "NO_TAIL", {
            length: "TaggedMember<Smi>",
            [.flexible_array_member_data_bytes as usize]: "Address" # "NAME(slots)",
        }),
        class!(FeedbackMetadata, HeapObject, "dispatch", {
            slot_count: "const int32_t",
            create_closure_slot_count: "const int32_t",
        }),
        class!(FeedbackVector, HeapObject, "dispatch" # "TAIL_LENGTH(length)", {
            length: "const int32_t" # "CONST",
            invocation_count: "std::atomic<int32_t>",
            invocation_count_before_stable: "std::atomic<uint8_t>",
            osr_state: "OsrState" = "FeedbackVector::OsrState {OsrUrgencyBits: uint32_t 0 3, MaybeHasTurbofanOsrCodeBit: bool 3 1, \
                MaybeHasMaglevOsrCodeBit: bool 4 1, DontUseTheseBitsUnlessBeneficialBits: uint32_t 5 3}",
            flags: "Flags" = "FeedbackVector::Flags {TieringInProgressBit: bool 0 1, OsrTieringInProgressBit: bool 1 1, \
                InterruptBudgetResetByIcChangeBit: bool 2 1, AllYourBitsAreBelongToJgruberBits: uint32_t 3 13}",
            shared_function_info: "const TaggedMember<SharedFunctionInfo>",
            closure_feedback_cell_array: "const TaggedMember<ClosureFeedbackCellArray>",
            parent_feedback_cell: "const TaggedMember<FeedbackCell>",
            [.flexible_array_member_data]: "TaggedMember<MaybeObject>" # "NAME(raw_feedback_slots)" # "RELAXED",
        }),
        class!(Filler, HeapObject, "", {}),
        class!(FixedArrayBase, HeapObject, "abstract", {
            length: "uint32_t" # "CONST",
        }),
        class!(ByteArray, FixedArrayBase, "dispatch" # "TAIL_LENGTH(length)", {
            [.flexible_array_member_data]: "uint8_t" # "NAME(values)",
        }),
        class!(DescriptorLookupTable, ByteArray, "reuse_parent under=LookupTable", {}),
        class!(ClosureFeedbackCellArray, FixedArrayBase, "dispatch" # "TAIL_LENGTH(length)", {
            [.flexible_array_member_data]: "typename Super::ElementMemberT" = "TaggedMember<FeedbackCell>" # "NAME(objects)",
        }),
        class!(FixedArray, FixedArrayBase, "dispatch" # "TAIL_LENGTH(length)", {
            [.flexible_array_member_data]: "TaggedMember<Object>" # "NAME(objects)",
        }),
        class!(FixedArrayExact, FixedArray, "no_type", {}),
        class!(HashTableBase, FixedArray, "no_type", {}),
        class!(CompilationCacheTable, HashTableBase, "no_type", {}),
        class!(EphemeronHashTable, HashTableBase, "under=HashTable", {}),
        class!(GlobalDictionary, HashTableBase, "under=HashTable", {}),
        class!(NameDictionary, HashTableBase, "under=HashTable", {}),
        class!(NameToIndexHashTable, HashTableBase, "under=HashTable", {}),
        class!(NumberDictionary, HashTableBase, "under=HashTable", {}),
        class!(ObjectHashSet, HashTableBase, "no_type", {}),
        class!(ObjectHashTable, HashTableBase, "no_type", {}),
        class!(ObjectTwoHashTable, HashTableBase, "no_type", {}),
        class!(RegisteredSymbolTable, HashTableBase, "under=HashTable", {}),
        class!(SimpleNameDictionary, HashTableBase, "under=HashTable", {}),
        class!(SimpleNumberDictionary, HashTableBase, "under=HashTable", {}),
        class!(StringSet, HashTableBase, "no_type", {}),
        class!(OrderedHashMap, FixedArray, "", {}),
        class!(OrderedHashSet, FixedArray, "", {}),
        class!(OrderedNameDictionary, FixedArray, "", {}),
        class!(SmiStringCache, FixedArray, "no_type", {}),
        class!(SourceTextModuleInfo, FixedArray, "no_type", {}),
        class!(FixedDoubleArray, FixedArrayBase, "dispatch" # "TAIL_LENGTH(length)", {
            [.flexible_array_member_data]: "ElementMemberT" = "UnalignedValueMember<double>" # "NAME(values)" # "TYPE(float64_or_undefined_or_hole)",
        }),
        class!(ObjectBoilerplateDescription, FixedArrayBase, "dispatch" # "TAIL_LENGTH(length)", {
            backing_store_size: "TaggedMember<Smi>",
            flags: "TaggedMember<Smi>",
            [.flexible_array_member_data]: "typename Super::ElementMemberT" = "TaggedMember<Object>" # "NAME(objects)",
        }),
        class!(RegExpMatchInfo, FixedArrayBase, "dispatch" # "TAIL_LENGTH(length)", {
            number_of_capture_registers: "TaggedMember<Smi>",
            last_subject: "TaggedMember<String>",
            last_input: "TaggedMember<Object>",
            [.flexible_array_member_data]: "typename Super::ElementMemberT" = "TaggedMember<Smi>" # "NAME(objects)",
        }),
        class!(SloppyArgumentsElements, FixedArrayBase, "dispatch" # "TAIL_LENGTH(length)", {
            context: "TaggedMember<Context>",
            arguments: "TaggedMember<UnionOf<FixedArray, NumberDictionary>>",
            [.flexible_array_member_data]: "typename Super::ElementMemberT" = "TaggedMember<UnionOf<Smi, Hole>>" # "NAME(objects)" # "TYPE(Smi | TheHole)",
        }),
        class!(WeakFixedArray, FixedArrayBase, "dispatch" # "TAIL_LENGTH(length)", {
            [.flexible_array_member_data]: "TaggedMember<MaybeObject>" # "NAME(objects)",
        }),
        class!(NormalizedMapCache, WeakFixedArray, "no_type", {}),
        class!(TransitionArray, WeakFixedArray, "", {}),
        class!(WeakHomomorphicFixedArray, FixedArrayBase, "dispatch" # "TAIL_LENGTH(length)", {
            [.flexible_array_member_data]: "TaggedMember<MaybeObject>" # "NAME(objects)",
        }),
        class!(Foreign, HeapObject, "value=204 dispatch", {
            foreign_address: "ExternalPointerMember<kAnyForeignExternalPointerTagRange>",
        }),
        class!(FreeSpace, HeapObject, "", {
            size_in_tagged: "TaggedMember<Smi>",
            next: "TaggedMember<Smi>",
        }),
        class!(GcSafeCode, HeapObject, "no_type", {}),
        class!(HashSeedWrapper, HeapObject, "", {
            data: "UnalignedValueMember<HashSeed::Data>" = "UnalignedValueMember<Data>",
        }),
        class!(Hole, HeapObject, "", {
            payload: "char[65536]",
        }),
        class!(ArgumentsMarker, Hole, "reuse_parent", {}),
        class!(BasicBlockCountersMarker, Hole, "reuse_parent", {}),
        class!(ExceptionHole, Hole, "reuse_parent", {}),
        class!(HashTableHole, Hole, "reuse_parent", {}),
        class!(OptimizedOut, Hole, "reuse_parent", {}),
        class!(PromiseHole, Hole, "reuse_parent", {}),
        class!(PropertyCellHole, Hole, "reuse_parent", {}),
        class!(SelfReferenceMarker, Hole, "reuse_parent", {}),
        class!(StaleRegister, Hole, "reuse_parent", {}),
        class!(TdzHole, Hole, "reuse_parent", {}),
        class!(TerminationException, Hole, "reuse_parent", {}),
        class!(TheHole, Hole, "reuse_parent", {}),
        class!(UninitializedHole, Hole, "reuse_parent", {}),
        class!(InterceptorInfo, HeapObject, "dispatch", {
            data: "TaggedMember<Object>",
            flags: "Flags" = "InterceptorInfo::Flags {CanInterceptSymbolsBit: bool 0 1, NonMaskingBit: bool 1 1, NamedBit: bool 2 1, \
                HasNoSideEffectBit: bool 3 1, HasNewCallbacksSignatureBit: bool 4 1, HasDontDeletePropertyBit: bool 5 1}",
            getter: "ExternalPointerMember<kApiNamedPropertyGetterCallbackTag>",
            setter: "ExternalPointerMember<kApiNamedPropertySetterCallbackTag>",
            query: "ExternalPointerMember<kApiNamedPropertyQueryCallbackTag>",
            descriptor: "ExternalPointerMember<kApiNamedPropertyDescriptorCallbackTag>",
            deleter: "ExternalPointerMember<kApiNamedPropertyDeleterCallbackTag>",
            enumerator: "ExternalPointerMember<kApiNamedPropertyEnumeratorCallbackTag>",
            definer: "ExternalPointerMember<kApiNamedPropertyDefinerCallbackTag>",
            index_of: "ExternalPointerMember<kApiIndexedPropertyIndexOfCallbackTag>",
            iterable_to_list: "ExternalPointerMember<kApiIndexedPropertyIterableToListCallbackTag>",
        }),
        class!(JSReceiver, HeapObject, "abstract last", {
            properties_or_hash: "TaggedMember<PropertiesOrHash>" = "TaggedMember<UnionOf<Smi, SwissNameDictionary, FixedArrayBase, PropertyArray>>",
        }),
        class!(JSObject, JSReceiver, "last value=1057 dispatch", {
            elements: "TaggedMember<FixedArrayBase>",
        }),
        class!(JSAPIObjectWithEmbedderSlots, JSObject, "abstract", {
            cpp_heap_wrappable: "CppHeapPointerMember",
        }),
        class!(JSApiObject, JSAPIObjectWithEmbedderSlots, "value=1058", {}),
        class!(JSLastDummyApiObject, JSApiObject, "last value=2058", {}),
        class!(JSArrayBuffer, JSAPIObjectWithEmbedderSlots, "dispatch", {
            views_or_detach_key: "TaggedMember<UnionOf<Cell, Smi, Weak<JSArrayBufferView>>>",
            raw_byte_length: "UnalignedValueMember<uintptr_t>",
            raw_max_byte_length: "UnalignedValueMember<uintptr_t>",
            backing_store: "UnalignedValueMember<Address>",
            extension: "ExternalPointerMember<kArrayBufferExtensionTag>",
            bit_field: "std::atomic<Bits>" = "JSArrayBuffer::Bits {IsExternalBit: bool 0 1, IsDetachableBit: bool 1 1, WasDetachedBit: bool 2 1, \
                IsSharedBit: bool 3 1, IsResizableByJsBit: bool 4 1, IsImmutableBit: bool 5 1}",
        }),
        class!(JSArrayBufferView, JSAPIObjectWithEmbedderSlots, "abstract", {
            buffer: "TaggedMember<JSArrayBuffer>",
            bit_field: "std::atomic<Bits>" = "JSArrayBufferView::Bits {IsLengthTrackingBit: bool 0 1, IsBackedByRabBit: bool 1 1}",
            raw_byte_offset: "UnalignedValueMember<uintptr_t>",
            raw_byte_length: "UnalignedValueMember<uintptr_t>",
        }),
        class!(JSDataViewOrRabGsabDataView, JSArrayBufferView, "abstract", {
            data_pointer: "UnalignedValueMember<Address>",
        }),
        class!(JSDataView, JSDataViewOrRabGsabDataView, "dispatch", {}),
        class!(JSRabGsabDataView, JSDataViewOrRabGsabDataView, "dispatch", {}),
        class!(JSTypedArray, JSArrayBufferView, "dispatch", {
            raw_length: "UnalignedValueMember<uintptr_t>",
            external_pointer: "UnalignedValueMember<Address>",
            base_pointer: "TaggedMember<UnionOf<ByteArray, Smi>>",
        }),
        class!(JSDetachedTypedArray, JSTypedArray, "dispatch", {}),
        class!(Uint8JSTypedArray, JSTypedArray, "no_type", {}),
        class!(JSAccessorPropertyDescriptor, JSObject, "reuse_parent", {}),
        class!(JSArgumentsObject, JSObject, "dispatch", {}),
        class!(JSSloppyArgumentsObject, JSArgumentsObject, "reuse_parent", {}),
        class!(JSStrictArgumentsObject, JSArgumentsObject, "reuse_parent", {}),
        class!(JSArray, JSObject, "dispatch", {
            length: "TaggedMember<Number>",
        }),
        class!(JSRegExpResult, JSArray, "reuse_parent", {}),
        class!(JSRegExpResultWithIndices, JSRegExpResult, "reuse_parent", {}),
        class!(JSRegExpResultIndices, JSArray, "reuse_parent", {}),
        class!(TemplateLiteralObject, JSArray, "no_type", {
            raw: "TaggedMember<JSArray>",
            function_literal_id: "TaggedMember<Smi>",
            slot_id: "TaggedMember<Smi>",
        }),
        class!(JSArrayIterator, JSObject, "dispatch", {
            iterated_object: "TaggedMember<JSReceiver>",
            next_index: "TaggedMember<Number>",
            kind: "TaggedMember<Smi>" # "TYPE(SmiTagged<IterationKind>)",
        }),
        class!(JSAsyncFromSyncIterator, JSObject, "dispatch", {
            sync_iterator: "TaggedMember<JSReceiver>",
            next: "TaggedMember<Object>",
        }),
        class!(JSCollator, JSObject, "dispatch", {
            icu_collator: "TaggedMember<Foreign>",
            bound_compare: "TaggedMember<UnionOf<Undefined, JSFunction>>",
            locale: "TaggedMember<String>",
        }),
        class!(JSCollection, JSObject, "abstract", {
            table: "TaggedMember<Object>",
        }),
        class!(JSMap, JSCollection, "dispatch", {}),
        class!(JSSet, JSCollection, "dispatch", {}),
        class!(JSCollectionIterator, JSObject, "abstract", {
            table: "TaggedMember<Object>",
            index: "TaggedMember<Object>",
        }),
        class!(JSMapIterator, JSCollectionIterator, "abstract", {}),
        class!(JSMapKeyIterator, JSMapIterator, "", {}),
        class!(JSMapKeyValueIterator, JSMapIterator, "", {}),
        class!(JSMapValueIterator, JSMapIterator, "", {}),
        class!(JSSetIterator, JSCollectionIterator, "abstract", {}),
        class!(JSSetKeyValueIterator, JSSetIterator, "", {}),
        class!(JSSetValueIterator, JSSetIterator, "", {}),
        class!(JSContextExtensionObject, JSObject, "", {}),
        class!(JSCustomElementsObject, JSObject, "abstract first", {}),
        class!(JSPrimitiveWrapper, JSCustomElementsObject, "dispatch", {
            value: "TaggedMember<JSAny>",
        }),
        class!(JSSpecialObject, JSCustomElementsObject, "abstract first", {
            cpp_heap_wrappable: "CppHeapPointerMember",
        }),
        class!(JSGlobalObject, JSSpecialObject, "dispatch", {
            global_proxy: "TaggedMember<JSGlobalProxy>",
            global_proxy_for_api: "TaggedMember<JSGlobalProxy>",
        }),
        class!(JSGlobalProxy, JSSpecialObject, "dispatch", {}),
        class!(JSModuleNamespace, JSSpecialObject, "dispatch", {
            module: "TaggedMember<Module>",
        }),
        class!(JSDeferredModuleNamespace, JSModuleNamespace, "dispatch", {}),
        class!(JSSpecialApiObject, JSSpecialObject, "value=1040", {}),
        class!(JSDataPropertyDescriptor, JSObject, "reuse_parent", {}),
        class!(JSDate, JSObject, "dispatch", {
            value: "UnalignedDoubleMember",
            year: "TaggedMember<UnionOf<Smi, NaN>>",
            month: "TaggedMember<UnionOf<Smi, NaN>>",
            day: "TaggedMember<UnionOf<Smi, NaN>>",
            weekday: "TaggedMember<UnionOf<Smi, NaN>>",
            hour: "TaggedMember<UnionOf<Smi, NaN>>",
            min: "TaggedMember<UnionOf<Smi, NaN>>",
            sec: "TaggedMember<UnionOf<Smi, NaN>>",
            cache_stamp: "TaggedMember<UnionOf<Smi, NaN>>",
        }),
        class!(JSDateTimeFormat, JSObject, "dispatch", {
            locale: "TaggedMember<String>",
            icu_locale: "TaggedMember<Foreign>",
            icu_simple_date_format: "TaggedMember<Foreign>",
            icu_date_interval_format: "TaggedMember<Foreign>",
            bound_format: "TaggedMember<UnionOf<JSFunction, Undefined>>",
            flags: "SmiBitFieldMember<Flags>" = "JSDateTimeFormat::Flags {HourCycleBits: JSDateTimeFormat::HourCycle 0 3, \
                DateStyleBits: JSDateTimeFormat::DateTimeStyle 3 3, TimeStyleBits: JSDateTimeFormat::DateTimeStyle 6 3, \
                HasToLocaleStringTimeZoneBit: bool 9 1, ExplicitComponentsInOptionsBits: int32_t 10 11}",
        }),
        class!(JSDisplayNames, JSObject, "dispatch", {
            internal: "TaggedMember<CppGCManaged<DisplayNamesInternal>>" = "TaggedMember<CppGCManaged<v8::internal::DisplayNamesInternal>>",
            flags: "SmiBitFieldMember<Flags>" = "JSDisplayNames::Flags {StyleBits: JSDisplayNames::Style 0 2, \
                FallbackBit: JSDisplayNames::Fallback 2 1, LanguageDisplayBit: JSDisplayNames::LanguageDisplay 3 1}",
        }),
        class!(JSDisposableStackBase, JSObject, "dispatch", {
            stack: "TaggedMember<FixedArray>",
            status: "SmiBitFieldMember<Status>" = "JSDisposableStackBase::Status {StateBit: DisposableStackState 0 1, NeedsAwaitBit: bool 1 1, \
                HasAwaitedBit: bool 2 1, SuppressedErrorCreatedBit: bool 3 1, LengthBits: int32_t 4 27}",
            error: "TaggedMember<UnionOf<Object, Hole>>",
            error_message: "TaggedMember<UnionOf<Object, Hole>>",
        }),
        class!(JSAsyncDisposableStack, JSDisposableStackBase, "dispatch", {}),
        class!(JSSyncDisposableStack, JSDisposableStackBase, "dispatch", {}),
        class!(JSDurationFormat, JSObject, "dispatch", {
            style_flags: "SmiBitFieldMember<StyleFlags>" = "JSDurationFormat::StyleFlags {StyleBits: JSDurationFormat::Style 0 2, \
                YearsStyleBits: JSDurationFormat::FieldStyle 2 2, MonthsStyleBits: JSDurationFormat::FieldStyle 4 2, \
                WeeksStyleBits: JSDurationFormat::FieldStyle 6 2, DaysStyleBits: JSDurationFormat::FieldStyle 8 2, \
                HoursStyleBits: JSDurationFormat::FieldStyle 10 3, MinutesStyleBits: JSDurationFormat::FieldStyle 13 3, \
                SecondsStyleBits: JSDurationFormat::FieldStyle 16 3, MillisecondsStyleBits: JSDurationFormat::FieldStyle 19 3, \
                MicrosecondsStyleBits: JSDurationFormat::FieldStyle 22 3, NanosecondsStyleBits: JSDurationFormat::FieldStyle 25 3, \
                SeparatorBits: JSDurationFormat::Separator 28 2}",
            display_flags: "SmiBitFieldMember<DisplayFlags>" = "JSDurationFormat::DisplayFlags {YearsDisplayBit: JSDurationFormat::Display 0 1, \
                MonthsDisplayBit: JSDurationFormat::Display 1 1, WeeksDisplayBit: JSDurationFormat::Display 2 1, \
                DaysDisplayBit: JSDurationFormat::Display 3 1, HoursDisplayBit: JSDurationFormat::Display 4 1, \
                MinutesDisplayBit: JSDurationFormat::Display 5 1, SecondsDisplayBit: JSDurationFormat::Display 6 1, \
                MillisecondsDisplayBit: JSDurationFormat::Display 7 1, MicrosecondsDisplayBit: JSDurationFormat::Display 8 1, \
                NanosecondsDisplayBit: JSDurationFormat::Display 9 1, FractionalDigitsBits: int32_t 10 4}",
            icu_locale: "TaggedMember<Foreign>",
            icu_number_formatter: "TaggedMember<Foreign>",
        }),
        class!(JSError, JSObject, "", {}),
        class!(JSExternalObject, JSObject, "dispatch", {
            value: "ExternalPointerMember<kExternalObjectValueTagRange>",
        }),
        class!(JSFinalizationRegistry, JSObject, "dispatch", {
            native_context: "TaggedMember<NativeContext>",
            cleanup: "TaggedMember<JSCallable>",
            active_cells: "TaggedMember<UnionOf<WeakCell, Undefined>>",
            cleared_cells: "TaggedMember<UnionOf<WeakCell, Undefined>>",
            key_map: "TaggedMember<Object>",
            next_dirty: "TaggedMember<UnionOf<JSFinalizationRegistry, Undefined>>",
            flags: "SmiBitFieldMember<Flags>" = "JSFinalizationRegistry::Flags {ScheduledForCleanupBit: bool 0 1}",
        }),
        class!(JSFunctionOrBoundFunctionOrWrappedFunction, JSObject, "abstract", {}),
        class!(JSBoundFunction, JSFunctionOrBoundFunctionOrWrappedFunction, "dispatch", {
            bound_target_function: "TaggedMember<JSCallable>",
            bound_this: "TaggedMember<UnionOf<JSAny, SourceTextModule>>",
            bound_arguments: "TaggedMember<FixedArray>",
        }),
        class!(JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction, "abstract", {
            dispatch_handle: "JSDispatchHandleMember",
            shared_function_info: "TaggedMember<SharedFunctionInfo>",
            context: "TaggedMember<Context>",
            feedback_cell: "TaggedMember<FeedbackCell>",
        }),
        class!(JSFunctionWithPrototype, JSFunction, "last dispatch", {
            prototype_or_initial_map: "TaggedMember<UnionOf<JSReceiver, Map, Tuple2, TheHole>>",
        }),
        class!(JSArrayConstructor, JSFunctionWithPrototype, "", {}),
        class!(JSClassConstructor, JSFunctionWithPrototype, "last", {}),
        class!(JSPromiseConstructor, JSFunctionWithPrototype, "", {}),
        class!(JSRegExpConstructor, JSFunctionWithPrototype, "", {}),
        class!(TypedArrayConstructor, JSFunctionWithPrototype, "abstract", {}),
        class!(Bigint64TypedArrayConstructor, TypedArrayConstructor, "", {}),
        class!(Biguint64TypedArrayConstructor, TypedArrayConstructor, "", {}),
        class!(Float16TypedArrayConstructor, TypedArrayConstructor, "", {}),
        class!(Float32TypedArrayConstructor, TypedArrayConstructor, "", {}),
        class!(Float64TypedArrayConstructor, TypedArrayConstructor, "", {}),
        class!(Int16TypedArrayConstructor, TypedArrayConstructor, "", {}),
        class!(Int32TypedArrayConstructor, TypedArrayConstructor, "", {}),
        class!(Int8TypedArrayConstructor, TypedArrayConstructor, "", {}),
        class!(Uint16TypedArrayConstructor, TypedArrayConstructor, "", {}),
        class!(Uint32TypedArrayConstructor, TypedArrayConstructor, "", {}),
        class!(Uint8ClampedTypedArrayConstructor, TypedArrayConstructor, "", {}),
        class!(Uint8TypedArrayConstructor, TypedArrayConstructor, "", {}),
        class!(JSFunctionWithoutPrototype, JSFunction, "dispatch", {}),
        class!(WasmCapiFunction, JSFunction, "reuse_parent", {}),
        class!(WasmExportedFunction, JSFunction, "reuse_parent", {}),
        class!(WasmExternalFunction, JSFunction, "reuse_parent", {}),
        class!(JSWrappedFunction, JSFunctionOrBoundFunctionOrWrappedFunction, "dispatch", {
            wrapped_target_function: "TaggedMember<JSCallable>",
            context: "TaggedMember<NativeContext>",
        }),
        class!(JSGeneratorObject, JSObject, "dispatch", {
            function: "TaggedMember<JSFunction>",
            context: "TaggedMember<Context>",
            receiver: "TaggedMember<JSAny>",
            input_or_debug_pos: "TaggedMember<Object>",
            resume_mode: "TaggedMember<Smi>",
            continuation: "TaggedMember<Smi>",
            parameters_and_registers: "TaggedMember<FixedArray>",
        }),
        class!(JSAsyncFunctionObject, JSGeneratorObject, "dispatch", {
            promise: "TaggedMember<JSPromise>",
            await_resolve_closure: "TaggedMember<UnionOf<JSFunction, Undefined>>",
            await_reject_closure: "TaggedMember<UnionOf<JSFunction, Undefined>>",
        }),
        class!(JSAsyncGeneratorObject, JSGeneratorObject, "dispatch", {
            queue: "TaggedMember<UnionOf<AsyncGeneratorRequest, Undefined>>",
            is_awaiting: "TaggedMember<Smi>",
        }),
        class!(JSInternalPrototypeBase, JSObject, "abstract", {}),
        class!(JSArrayIteratorPrototype, JSInternalPrototypeBase, "", {}),
        class!(JSIteratorPrototype, JSInternalPrototypeBase, "", {}),
        class!(JSMapIteratorPrototype, JSInternalPrototypeBase, "", {}),
        class!(JSObjectPrototype, JSInternalPrototypeBase, "", {}),
        class!(JSPromisePrototype, JSInternalPrototypeBase, "", {}),
        class!(JSRegExpPrototype, JSInternalPrototypeBase, "", {}),
        class!(JSSetIteratorPrototype, JSInternalPrototypeBase, "", {}),
        class!(JSSetPrototype, JSInternalPrototypeBase, "", {}),
        class!(JSStringIteratorPrototype, JSInternalPrototypeBase, "", {}),
        class!(JSTypedArrayPrototype, JSInternalPrototypeBase, "", {}),
        class!(JSIteratorHelper, JSObject, "abstract", {
            state: "TaggedMember<Smi>" # "TYPE(SmiTagged<JSIteratorHelperState>)",
        }),
        class!(JSIteratorHelperSimple, JSIteratorHelper, "abstract", {
            underlying_iterator: "IteratorRecord" = "struct IteratorRecord",
        }),
        class!(JSIteratorConcatHelper, JSIteratorHelperSimple, "dispatch", {
            iterables: "TaggedMember<FixedArray>",
            current: "TaggedMember<Smi>",
        }),
        class!(JSIteratorDropHelper, JSIteratorHelperSimple, "dispatch", {
            remaining: "TaggedMember<Number>",
        }),
        class!(JSIteratorFilterHelper, JSIteratorHelperSimple, "dispatch", {
            predicate: "TaggedMember<JSCallable>",
            counter: "TaggedMember<Number>",
        }),
        class!(JSIteratorFlatMapHelper, JSIteratorHelperSimple, "dispatch", {
            mapper: "TaggedMember<JSCallable>",
            counter: "TaggedMember<Number>",
            inner_iterator: "IteratorRecord" = "struct IteratorRecord",
        }),
        class!(JSIteratorMapHelper, JSIteratorHelperSimple, "dispatch", {
            mapper: "TaggedMember<JSCallable>",
            counter: "TaggedMember<Number>",
        }),
        class!(JSIteratorTakeHelper, JSIteratorHelperSimple, "dispatch", {
            remaining: "TaggedMember<Number>",
        }),
        class!(JSIteratorZipHelper, JSIteratorHelper, "dispatch", {
            underlying_iterators: "TaggedMember<FixedArray>",
            mode: "TaggedMember<Smi>" # "TYPE(SmiTagged<JSIteratorZipHelperMode>)",
            active_count: "TaggedMember<Smi>",
            padding: "TaggedMember<FixedArray>",
        }),
        class!(JSIteratorZipKeyedHelper, JSIteratorZipHelper, "dispatch", {
            keys: "TaggedMember<FixedArray>",
        }),
        class!(JSIteratorResult, JSObject, "reuse_parent", {}),
        class!(JSListFormat, JSObject, "dispatch", {
            locale: "TaggedMember<String>",
            icu_formatter: "TaggedMember<Foreign>",
            flags: "SmiBitFieldMember<Flags>" = "JSListFormat::Flags {StyleBits: JSListFormat::Style 0 2, TypeBits: JSListFormat::Type 2 2}",
        }),
        class!(JSLocale, JSObject, "dispatch", {
            icu_locale: "TaggedMember<Foreign>",
        }),
        class!(JSMessageObject, JSObject, "dispatch", {
            message_type: "TaggedMember<Smi>",
            argument: "TaggedMember<Object>",
            script: "TaggedMember<Script>",
            stack_trace: "TaggedMember<UnionOf<StackTraceInfo, TheHole>>",
            shared_info: "TaggedMember<UnionOf<SharedFunctionInfo, Smi>>",
            bytecode_offset: "TaggedMember<Smi>",
            start_position: "TaggedMember<Smi>",
            end_position: "TaggedMember<Smi>",
            error_level: "TaggedMember<Smi>",
        }),
        class!(JSNumberFormat, JSObject, "dispatch", {
            locale: "TaggedMember<String>",
            icu_number_formatter: "TaggedMember<Foreign>",
            bound_format: "TaggedMember<UnionOf<JSFunction, Undefined>>",
        }),
        class!(JSObjectExact, JSObject, "no_type", {}),
        class!(JSObjectWithEmbedderSlots, JSObject, "dispatch", {}),
        class!(JSPromise, JSObjectWithEmbedderSlots, "dispatch", {
            reactions_or_result: "TaggedMember<UnionOf<PromiseReaction, JSAny>>",
            flags: "SmiBitFieldMember<Flags>" = "JSPromise::Flags {StatusBits: Promise::PromiseState 0 2, IsNativeResolverInvokedBit: bool 2 1, \
                HasHandlerBit: bool 3 1, IsSilentBit: bool 4 1, AsyncTaskIdBits: uint32_t 5 26}",
        }),
        class!(JSPluralRules, JSObject, "dispatch", {
            locale: "TaggedMember<String>",
            flags: "SmiBitFieldMember<Flags>" = "JSPluralRules::Flags {TypeBit: JSPluralRules::Type 0 1}",
            internal: "TaggedMember<CppGCManaged<PluralRulesInternal>>" = "TaggedMember<CppGCManaged<v8::internal::PluralRulesInternal>>",
        }),
        class!(JSPromiseWithResolversResult, JSObject, "reuse_parent", {}),
        class!(JSProxyRevocableResult, JSObject, "reuse_parent", {}),
        class!(JSRawJson, JSObject, "dispatch", {}),
        class!(JSRegExp, JSObject, "dispatch", {
            data: "TrustedPointerMember<RegExpData, kRegExpDataTrustedPointerTag>",
            flags: "TaggedMember<Object>" # "TYPE(SmiTagged<JSRegExpFlags> | Undefined)",
        }),
        class!(JSRegExpStringIterator, JSObject, "dispatch", {
            iterating_reg_exp: "TaggedMember<JSReceiver>",
            iterated_string: "TaggedMember<String>",
            flags: "SmiBitFieldMember<Flags>" = "JSRegExpStringIterator::Flags {DoneBit: bool 0 1, GlobalBit: bool 1 1, UnicodeBit: bool 2 1}",
        }),
        class!(JSRelativeTimeFormat, JSObject, "dispatch", {
            locale: "TaggedMember<String>",
            numbering_system: "TaggedMember<String>",
            icu_formatter: "TaggedMember<Foreign>",
            flags: "SmiBitFieldMember<Flags>" = "JSRelativeTimeFormat::Flags {NumericBit: JSRelativeTimeFormat::Numeric 0 1}",
        }),
        class!(JSSegmentDataObject, JSObject, "no_type", {
            segment: "TaggedMember<String>",
            index: "TaggedMember<Number>",
            input: "TaggedMember<String>",
        }),
        class!(JSSegmentDataObjectWithIsWordLike, JSSegmentDataObject, "no_type", {
            is_word_like: "TaggedMember<Boolean>",
        }),
        class!(JSSegmentIterator, JSObject, "dispatch", {
            icu_iterator_with_text: "TaggedMember<CppGCManaged<IcuBreakIteratorWithText>>" = "TaggedMember<CppGCManaged<v8::internal::IcuBreakIteratorWithText>>",
            raw_string: "TaggedMember<String>",
            flags: "SmiBitFieldMember<Flags>" = "JSSegmentIterator::Flags {GranularityBits: JSSegmenter::Granularity 0 2}",
        }),
        class!(JSSegmenter, JSObject, "dispatch", {
            locale: "TaggedMember<String>",
            icu_break_iterator: "TaggedMember<Foreign>",
            flags: "SmiBitFieldMember<Flags>" = "JSSegmenter::Flags {GranularityBits: JSSegmenter::Granularity 0 2}",
        }),
        class!(JSSegments, JSObject, "dispatch", {
            icu_iterator_with_text: "TaggedMember<CppGCManaged<IcuBreakIteratorWithText>>" = "TaggedMember<CppGCManaged<v8::internal::IcuBreakIteratorWithText>>",
            raw_string: "TaggedMember<String>",
            flags: "SmiBitFieldMember<Flags>" = "JSSegments::Flags {GranularityBits: JSSegmenter::Granularity 0 2}",
        }),
        class!(JSShadowRealm, JSObject, "dispatch", {
            native_context: "TaggedMember<NativeContext>",
        }),
        class!(JSStringIterator, JSObject, "dispatch", {
            string: "TaggedMember<String>",
            index: "TaggedMember<Smi>",
        }),
        class!(JSTemporalDuration, JSObject, "dispatch", {
            duration: "TaggedMember<CppGCManaged<temporal_rs::Duration>>",
        }),
        class!(JSTemporalInstant, JSObject, "dispatch", {
            instant: "TaggedMember<CppGCManaged<temporal_rs::Instant>>",
        }),
        class!(JSTemporalPlainDate, JSObject, "dispatch", {
            date: "TaggedMember<CppGCManaged<temporal_rs::PlainDate>>",
        }),
        class!(JSTemporalPlainDateTime, JSObject, "dispatch", {
            date_time: "TaggedMember<CppGCManaged<temporal_rs::PlainDateTime>>",
        }),
        class!(JSTemporalPlainMonthDay, JSObject, "dispatch", {
            month_day: "TaggedMember<CppGCManaged<temporal_rs::PlainMonthDay>>",
        }),
        class!(JSTemporalPlainTime, JSObject, "dispatch", {
            time: "TaggedMember<CppGCManaged<temporal_rs::PlainTime>>",
        }),
        class!(JSTemporalPlainYearMonth, JSObject, "dispatch", {
            year_month: "TaggedMember<CppGCManaged<temporal_rs::PlainYearMonth>>",
        }),
        class!(JSTemporalZonedDateTime, JSObject, "dispatch", {
            zoned_date_time: "TaggedMember<CppGCManaged<temporal_rs::ZonedDateTime>>",
        }),
        class!(JSUint8ArraySetFromResult, JSObject, "reuse_parent", {}),
        class!(JSV8BreakIterator, JSObject, "dispatch", {
            locale: "TaggedMember<String>",
            icu_iterator_with_text: "TaggedMember<CppGCManaged<IcuBreakIteratorWithText>>" = "TaggedMember<CppGCManaged<v8::internal::IcuBreakIteratorWithText>>",
            bound_adopt_text: "TaggedMember<UnionOf<Undefined, JSFunction>>",
            bound_first: "TaggedMember<UnionOf<Undefined, JSFunction>>",
            bound_next: "TaggedMember<UnionOf<Undefined, JSFunction>>",
            bound_current: "TaggedMember<UnionOf<Undefined, JSFunction>>",
            bound_break_type: "TaggedMember<UnionOf<Undefined, JSFunction>>",
        }),
        class!(JSValidIteratorWrapper, JSObject, "dispatch", {
            underlying: "IteratorRecord" = "struct IteratorRecord",
        }),
        class!(JSWeakCollection, JSObject, "abstract", {
            table: "TaggedMember<Object>",
        }),
        class!(JSWeakMap, JSWeakCollection, "dispatch", {}),
        class!(JSWeakSet, JSWeakCollection, "dispatch", {}),
        class!(JSWeakRef, JSObject, "dispatch", {
            target: "TaggedMember<UnionOf<Symbol, JSReceiver, Undefined>>",
        }),
        class!(WasmCustomMapWrapper, JSObject, "dispatch", {
            wrapped: "TaggedMember<WasmCustomMap>",
        }),
        class!(WasmExceptionPackage, JSObject, "", {}),
        class!(WasmGlobalObject, JSObject, "dispatch", {
            trusted_data: "TrustedPointerMember<WasmTrustedInstanceData, kWasmTrustedInstanceDataTrustedPointerTag>",
            buffer: "TaggedMember<BufferType>" = "TaggedMember<UnionOf<ByteArray, FixedArray>>",
            offset: "TaggedMember<Smi>",
            raw_type: "TaggedMember<Smi>",
            is_mutable: "TaggedMember<Smi>",
        }),
        class!(WasmInstanceObject, JSObject, "dispatch", {
            trusted_data: "TrustedPointerMember<WasmTrustedInstanceData, kWasmTrustedInstanceDataTrustedPointerTag>",
            module_object: "TaggedMember<WasmModuleObject>",
            exports_object: "TaggedMember<JSObject>",
        }),
        class!(WasmMemoryObject, JSObject, "dispatch", {
            array_buffer: "TaggedMember<UnionOf<JSArrayBuffer, Undefined>>",
            managed_backing_store: "TaggedMember<CppGCManaged<BackingStore>>" = "TaggedMember<CppGCManaged<v8::internal::BackingStore>>",
            maximum_pages: "TaggedMember<Smi>",
            instances: "TaggedMember<WeakArrayList>",
            address_type: "uint8_t" # "TYPE(AddressType)",
            padding_for_flags_0: "uint8_t",
            padding_for_flags_1: "uint16_t",
        }),
        class!(WasmModuleObject, JSObject, "dispatch", {
            managed_native_module: "TaggedMember<CppGCManaged<wasm::NativeModule>>" = "TaggedMember<CppGCManaged<v8::internal::wasm::NativeModule>>",
            script: "TaggedMember<Script>",
        }),
        class!(WasmSuspendingObject, JSObject, "dispatch", {
            callable: "TaggedMember<JSReceiver>",
        }),
        class!(WasmTableObject, JSObject, "dispatch", {
            entries: "TaggedMember<FixedArray>",
            current_length: "TaggedMember<Smi>",
            maximum_length: "TaggedMember<UnionOf<Smi, HeapNumber, BigInt, Undefined>>",
            raw_type: "TaggedMember<Smi>",
            trusted_dispatch_table: "TrustedPointerMember<WasmDispatchTable, kWasmDispatchTableTrustedPointerTag>",
            trusted_data: "TrustedPointerMember<WasmTrustedInstanceData, kWasmTrustedInstanceDataTrustedPointerTag>",
            address_type: "uint8_t" # "TYPE(AddressType)",
            padding_for_address_type_0: "uint8_t",
            padding_for_address_type_1: "uint16_t",
        }),
        class!(WasmTagObject, JSObject, "dispatch", {
            tag: "TaggedMember<HeapObject>",
            canonical_type_index: "TaggedMember<Smi>",
            trusted_data: "TrustedPointerMember<WasmTrustedInstanceData, kWasmTrustedInstanceDataTrustedPointerTag>",
        }),
        class!(WasmValueObject, JSObject, "", {}),
        class!(JSProxy, JSReceiver, "dispatch", {
            target: "TaggedMember<UnionOf<JSReceiver, Null>>",
            handler: "TaggedMember<UnionOf<JSReceiver, Null>>",
            flags: "int32_t",
        }),
        class!(WasmObject, JSReceiver, "abstract", {}),
        class!(WasmArray, WasmObject, "first dispatch", {
            length: "uint32_t",
        }),
        class!(WasmStruct, WasmObject, "last dispatch", {}),
        class!(Map, HeapObject, "dispatch", {
            instance_size_in_words: "std::atomic<uint8_t>",
            inobject_properties_start_or_constructor_function_index: "std::atomic<uint8_t>",
            used_or_unused_instance_size_in_words: "std::atomic<uint8_t>",
            visitor_id: "std::atomic<uint8_t>",
            instance_type: "std::atomic<uint16_t>" # "TYPE(InstanceType)",
            bit_field: "std::atomic<Bits1>" = "Map::Bits1 {IsCallableBit: bool 0 1, IsUndetectableBit: bool 1 1, HasNamedInterceptorBit: bool 2 1, \
                IsAccessCheckNeededBit: bool 3 1, HasIndexedInterceptorBit: bool 4 1, IsConstructorBit: bool 5 1, IsExtendedMapBit: bool 6 1}",
            bit_field2: "Bits2" = "Map::Bits2 {NewTargetIsBaseBit: bool 0 1, IsImmutablePrototypeBit: bool 1 1, ElementsKindBits: ElementsKind 2 6}",
            bit_field3: "std::atomic<Bits3>" = "Map::Bits3 {EnumLengthBits: int32_t 0 10, NumberOfOwnDescriptorsBits: int32_t 10 10, \
                IsPrototypeMapBit: bool 20 1, IsDictionaryMapBit: bool 21 1, OwnsDescriptorsBit: bool 22 1, IsInRetainedMapListBit: bool 23 1, \
                IsDeprecatedBit: bool 24 1, IsUnstableBit: bool 25 1, IsMigrationTargetBit: bool 26 1, IsExtensibleBit: bool 27 1, \
                MayHaveInterestingPropertiesBit: bool 28 1, ConstructionCounterBits: int32_t 29 3}",
            prototype: "TaggedMember<JSPrototype>",
            constructor_or_back_pointer_or_native_context: "TaggedMember<Object>",
            instance_descriptors: "TaggedMember<UnionOf<DescriptorArray, WasmStruct>>",
            dependent_code: "TaggedMember<UnionOf<DependentCode, Map>>",
            prototype_validity_cell: "TaggedMember<UnionOf<Zero, Cell>>",
            transitions_or_prototype_info: "TaggedMember<UnionOf<Zero, MaybeWeak<Map>, TransitionArray, PrototypeInfo, PrototypeSharedClosureInfo>>" = "TaggedMember<UnionOf<Zero, Map, Weak<Map>, TransitionArray, PrototypeInfo, PrototypeSharedClosureInfo>>",
        }),
        class!(ExtendedMap, Map, "reuse_parent", {
            bit_field_ex: "std::atomic<BitsEx>" = "ExtendedMap::BitsEx {MapKindBits: ExtendedMapKind 0 3, MapSizeInWordsBits: uint8_t 3 5}",
        }),
        class!(JSInterceptorMap, ExtendedMap, "reuse_parent", {
            flags: "uint8_t",
            extended_padding: "uint8_t[2]",
            named_interceptor: "TaggedMember<InterceptorInfo>",
            indexed_interceptor: "TaggedMember<InterceptorInfo>",
            fast_case_validity_cell: "TaggedMember<Cell>",
        }),
        class!(WasmCustomMap, Map, "dispatch", {
            js_wrapper: "TaggedMember<Union<WasmCustomMapWrapper, Null>>" = "TaggedMember<UnionOf<WasmCustomMapWrapper, Null>>",
            native_context_for_wrapper: "TaggedMember<NativeContext>",
        }),
        class!(MegaDomHandler, HeapObject, "dispatch", {
            accessor: "TaggedMember<MaybeObject>",
            context: "TaggedMember<MaybeObject>",
        }),
        class!(Module, HeapObject, "abstract", {
            exports: "TaggedMember<ObjectHashTable>",
            hash: "TaggedMember<Smi>",
            status: "TaggedMember<Smi>",
            module_namespace: "TaggedMember<UnionOf<Cell, Undefined>>",
            deferred_module_namespace: "TaggedMember<UnionOf<Cell, Undefined>>",
            exception: "TaggedMember<Object>",
            top_level_capability: "TaggedMember<UnionOf<JSPromise, Undefined>>",
        }),
        class!(SourceTextModule, Module, "dispatch", {
            code: "TaggedMember<UnionOf<SharedFunctionInfo, JSFunction, JSGeneratorObject>>",
            regular_exports: "TaggedMember<FixedArray>",
            regular_imports: "TaggedMember<FixedArray>",
            requested_modules: "TaggedMember<FixedArray>",
            import_meta: "TaggedMember<UnionOf<TheHole, JSObject>>" # "ACQ_REL",
            cycle_root: "TaggedMember<UnionOf<SourceTextModule, TheHole>>",
            async_parent_modules: "TaggedMember<ArrayList>",
            dfs_index: "TaggedMember<Smi>",
            dfs_ancestor_index: "TaggedMember<Smi>",
            pending_async_dependencies: "TaggedMember<Smi>",
            flags: "SmiBitFieldMember<Flags>" = "SourceTextModule::Flags {HasToplevelAwaitBit: bool 0 1, AsyncEvaluationOrdinalBits: uint32_t 1 30}",
        }),
        class!(SyntheticModule, Module, "dispatch", {
            name: "TaggedMember<String>",
            export_names: "TaggedMember<FixedArray>",
            evaluation_steps: "TaggedMember<Foreign>",
            host_defined_options: "TaggedMember<Object>",
        }),
        class!(OnHeapBasicBlockProfilerData, HeapObject, "dispatch", {
            block_ids: "TaggedMember<ByteArray>" # "TYPE(FixedInt32Array)",
            counts: "TaggedMember<ByteArray>" # "TYPE(FixedUInt32Array)",
            branches: "TaggedMember<ByteArray>" # "TYPE(PodArrayOfIntegerPairs)",
            name: "TaggedMember<String>",
            schedule: "TaggedMember<String>",
            code: "TaggedMember<String>",
            hash: "TaggedMember<Smi>",
        }),
        class!(PreparseData, HeapObject, "dispatch" # "NO_TAIL", {
            data_length: "const int32_t",
            children_length: "const int32_t",
            [.flexible_array_member_data]: "char" # "NAME(data_and_children)",
        }),
        class!(PrimitiveHeapObject, HeapObject, "abstract", {}),
        class!(BigIntBase, PrimitiveHeapObject, "", {
            bitfield: "std::atomic_uint32_t",
            [.flexible_array_member_data]: "UnalignedValueMember<digit_t>" = "UnalignedValueMember<uintptr_t>" # "NAME(raw_digits)",
        }),
        class!(BigInt, BigIntBase, "no_type", {}),
        class!(FreshlyAllocatedBigInt, BigIntBase, "reuse_parent", {}),
        class!(HeapNumber, PrimitiveHeapObject, "dispatch", {
            value: "UnalignedDoubleMember",
        }),
        class!(Name, PrimitiveHeapObject, "abstract", {
            raw_hash_field: "std::atomic<Hash>" = "Name::Hash {HashFieldTypeBits: Name::HashFieldType 0 2, HashBits: uint32_t 2 30, \
                ArrayIndexValueBits: uint32_t 2 24, ArrayIndexLengthBits: uint32_t 26 6, IsInternalizedForwardingIndexBit: bool 2 1, \
                IsExternalForwardingIndexBit: bool 3 1, ForwardingIndexValueBits: uint32_t 4 28}",
        }),
        class!(String, Name, "abstract flag_bits=7", {
            length: "uint32_t" # "CONST" # "TYPE(int32)",
        }),
        class!(ConsString, String, "no_type", {
            first: "TaggedMember<String>",
            second: "TaggedMember<String>",
        }),
        class!(InternalizedString, String, "no_type", {}),
        class!(SeqString, String, "no_type", {}),
        class!(SeqOneByteString, SeqString, "no_type" # "TAIL_LENGTH(length)", {
            [.flexible_array_member_data]: "Char" = "uint8_t" # "CONST" # "NAME(chars)" # "TYPE(char8)",
        }),
        class!(SeqTwoByteString, SeqString, "no_type" # "TAIL_LENGTH(length)", {
            [.flexible_array_member_data]: "Char" = "uint16_t" # "CONST" # "NAME(chars)" # "TYPE(char16)",
        }),
        class!(SlicedString, String, "no_type", {
            parent: "TaggedMember<String>",
            offset: "TaggedMember<Smi>",
        }),
        class!(ThinString, String, "no_type", {
            actual: "TaggedMember<InternalizedString>",
        }),
        class!(UncachedExternalString, String, "reuse_parent", {
            resource: "CppHeapPointerMember",
        }),
        class!(ExternalString, UncachedExternalString, "no_type", {
            resource_data: "ExternalPointerMember<kExternalStringResourceDataTag>",
        }),
        class!(ExternalOneByteString, ExternalString, "no_type", {}),
        class!(ExternalTwoByteString, ExternalString, "no_type", {}),
        class!(Symbol, Name, "dispatch", {
            flags: "Flags" = "Symbol::Flags {PrivateSymbolKindBits: PrivateSymbolKind 0 2, IsWellKnownSymbolBit: bool 2 1, \
                IsInPublicSymbolTableBit: bool 3 1, IsInterestingSymbolBit: bool 4 1}",
            description: "TaggedMember<UnionOf<String, Undefined>>",
        }),
        class!(Oddball, PrimitiveHeapObject, "last value=131 dispatch", {
            to_number_raw: "UnalignedDoubleMember",
            to_string: "TaggedMember<String>",
            to_number: "TaggedMember<Number>",
            type_of: "TaggedMember<String>",
            kind: "const TaggedMember<Smi>",
        }),
        class!(Boolean, Oddball, "no_type", {}),
        class!(False, Boolean, "reuse_parent under=Oddball", {}),
        class!(True, Boolean, "reuse_parent under=Oddball", {}),
        class!(Null, Oddball, "reuse_parent", {}),
        class!(Undefined, Oddball, "reuse_parent", {}),
        class!(PropertyArray, HeapObject, "dispatch" # "NO_TAIL", {
            length_and_hash: "TaggedMember<Smi>",
            [.flexible_array_member_data]: "TaggedMember<Object>" # "NAME(objects)",
        }),
        class!(PropertyCell, HeapObject, "dispatch", {
            name: "TaggedMember<Name>",
            property_details_raw: "TaggedMember<Smi>",
            value: "TaggedMember<Object>",
            dependent_code: "TaggedMember<DependentCode>",
        }),
        class!(ScopeInfo, HeapObject, "dispatch" # "NO_TAIL", {
            flags: "std::atomic<Flags>" = "ScopeInfo::Flags {ScopeTypeBits: ScopeType 0 4, SloppyEvalCanExtendVarsBit: bool 4 1, \
                LanguageModeBit: LanguageMode 5 1, DeclarationScopeBit: bool 6 1, ReceiverVariableBits: VariableAllocationInfo 7 2, \
                ClassScopeHasPrivateBrandBit: bool 9 1, HasSavedClassVariableBit: bool 10 1, AllocatesArgumentsBit: bool 11 1, \
                FunctionVariableBits: VariableAllocationInfo 12 2, HasInferredFunctionNameBit: bool 14 1, HasSimpleParametersBit: bool 15 1, \
                FunctionKindBits: FunctionKind 16 5, HasOuterScopeInfoBit: bool 21 1, IsDebugEvaluateScopeBit: bool 22 1, \
                ForceContextAllocationBit: bool 23 1, PrivateNameLookupSkipsOuterClassBit: bool 24 1, HasContextExtensionSlotBit: bool 25 1, \
                SomeContextHasExtensionBit: bool 26 1, IsHiddenBit: bool 27 1, IsWrappedFunctionBit: bool 28 1, HasContextCellsBit: bool 29 1, \
                IsHoistedInContextBit: bool 30 1}" # "CONST" # "RELAXED",
            parameter_count: "TaggedMember<Smi>",
            context_local_count: "TaggedMember<Smi>" # "CONST",
            position_info: "PositionInfo" = "struct PositionInfo",
            [.flexible_array_member_data]: "TaggedMember<Object>" # "NAME(data)",
        }),
        class!(ScriptContextTable, HeapObject, "dispatch" # "TAIL_LENGTH(capacity)", {
            capacity: "uint32_t" # "CONST",
            length: "uint32_t",
            names_to_context_index: "TaggedMember<NameToIndexHashTable>",
            [.flexible_array_member_data]: "typename Super::ElementMemberT" = "TaggedMember<Context>" # "NAME(objects)",
        }),
        class!(SharedFunctionInfo, HeapObject, "dispatch", {
            trusted_function_data: "TrustedPointerMember<ExposedTrustedObject, kTrustedDataTrustedPointerRange>" # "CUSTOM_WEAK",
            untrusted_function_data: "TaggedMember<Object>",
            name_or_scope_info: "TaggedMember<UnionOf<Smi, String, ScopeInfo>>",
            outer_scope_info_or_feedback_metadata: "TaggedMember<UnionOf<ScopeInfo, FeedbackMetadata, TheHole>>",
            script: "TaggedMember<HeapObject>" # "TYPE(Script | Undefined)",
            length: "uint16_t",
            formal_parameter_count: "uint16_t",
            function_token_offset: "uint16_t",
            expected_nof_properties: "uint8_t",
            flags2: "Flags2" = "SharedFunctionInfo::Flags2 {ClassScopeHasPrivateBrandBit: bool 0 1, HasStaticPrivateMethodsOrAccessorsBit: bool 1 1, \
                IsSparkplugCompilingBit: bool 2 1, MaglevCompilationFailedBit: bool 3 1, CachedTieringDecisionBits: CachedTieringDecision 4 3, \
                FunctionContextIndependentCompiledBit: bool 7 1}",
            flags: "std::atomic<Flags>" = "SharedFunctionInfo::Flags {FunctionKindBits: FunctionKind 0 5, IsNativeBit: bool 5 1, \
                IsStrictBit: bool 6 1, FunctionSyntaxKindBits: FunctionSyntaxKind 7 3, IsClassConstructorBit: bool 10 1, \
                HasDuplicateParametersBit: bool 11 1, AllowLazyCompilationBit: bool 12 1, FunctionMapIndexBits: uint32_t 13 5, \
                DisabledOptimizationReasonBits: BailoutReason 18 4, RequiresInstanceMembersInitializerBit: bool 22 1, ConstructAsBuiltinBit: bool 23 1, \
                NameShouldPrintAsAnonymousBit: bool 24 1, HasReportedBinaryCoverageBit: bool 25 1, IsTopLevelBit: bool 26 1, \
                PropertiesAreFinalBit: bool 27 1, PrivateNameLookupSkipsOuterClassBit: bool 28 1, IsHoistedInContextBit: bool 29 1, \
                ClassInitializerAllowsAwaitBit: bool 30 1}",
            function_literal_id: "std::atomic<int32_t>",
            unique_id: "int32_t",
            age: "std::atomic<uint16_t>",
            feedback_slot: "std::atomic<uint16_t>",
        }),
        class!(SmallOrderedHashTable, HeapObject, "abstract", {}),
        class!(SmallOrderedHashMap, SmallOrderedHashTable, "dispatch" # "NO_TAIL", {
            number_of_elements: "uint8_t",
            number_of_deleted_elements: "uint8_t",
            number_of_buckets: "uint8_t" # "CONST",
            padding: "uint8_t[1]",
            [.flexible_array_member_data]: "TaggedMember<Object>" # "NAME(data_table)",
        }),
        class!(SmallOrderedHashSet, SmallOrderedHashTable, "dispatch" # "NO_TAIL", {
            number_of_elements: "uint8_t",
            number_of_deleted_elements: "uint8_t",
            number_of_buckets: "uint8_t" # "CONST",
            padding: "uint8_t[1]",
            [.flexible_array_member_data]: "TaggedMember<Object>" # "NAME(data_table)",
        }),
        class!(SmallOrderedNameDictionary, SmallOrderedHashTable, "dispatch" # "NO_TAIL", {
            hash: "int32_t",
            padding_0: "char[0]",
            number_of_elements: "uint8_t",
            number_of_deleted_elements: "uint8_t",
            number_of_buckets: "uint8_t" # "CONST",
            padding_1: "uint8_t[1]",
            [.flexible_array_member_data]: "TaggedMember<Object>" # "NAME(data_table)",
        }),
        class!(SortState, HeapObject, "dispatch", {
            receiver: "TaggedMember<JSReceiver>",
            initial_receiver_map: "TaggedMember<Map>",
            initial_receiver_length: "TaggedMember<Number>",
            user_cmp_fn: "TaggedMember<UnionOf<JSCallable, Undefined>>",
            is_reset_to_generic: "TaggedMember<Boolean>",
            min_gallop: "TaggedMember<Smi>",
            pending_runs_size: "TaggedMember<Smi>",
            pending_runs: "TaggedMember<FixedArray>",
            pending_powers: "TaggedMember<FixedArray>",
            work_array: "TaggedMember<FixedArray>",
            temp_array: "TaggedMember<FixedArray>",
            sort_length: "TaggedMember<Smi>",
            number_of_undefined: "TaggedMember<Smi>",
        }),
        class!(Struct, HeapObject, "abstract", {}),
        class!(AccessCheckInfo, Struct, "dispatch", {
            callback: "TaggedMember<UnionOf<Foreign, Zero, Undefined>>",
            named_interceptor: "TaggedMember<UnionOf<InterceptorInfo, Zero, Undefined>>",
            indexed_interceptor: "TaggedMember<UnionOf<InterceptorInfo, Zero, Undefined>>",
            data: "TaggedMember<Object>",
        }),
        class!(AccessorPair, Struct, "", {
            getter: "TaggedMember<Object>",
            setter: "TaggedMember<Object>",
        }),
        class!(AliasedArgumentsEntry, Struct, "dispatch", {
            aliased_context_slot: "const TaggedMember<Smi>",
        }),
        class!(ArrayBoilerplateDescription, Struct, "dispatch", {
            flags: "const TaggedMember<Smi>",
            constant_elements: "const TaggedMember<FixedArrayBase>",
        }),
        class!(AsyncGeneratorRequest, Struct, "dispatch", {
            next: "TaggedMember<UnionOf<AsyncGeneratorRequest, Undefined>>",
            resume_mode: "TaggedMember<Smi>",
            value: "TaggedMember<Object>",
            promise: "TaggedMember<JSPromise>",
        }),
        class!(BreakPoint, Struct, "dispatch", {
            id: "const TaggedMember<Smi>",
            condition: "const TaggedMember<String>",
        }),
        class!(BreakPointInfo, Struct, "dispatch", {
            source_position: "const TaggedMember<Smi>",
            break_points: "TaggedMember<UnionOf<FixedArray, BreakPoint, Undefined>>",
        }),
        class!(BytecodeWrapper, Struct, "dispatch", {
            bytecode: "TrustedPointerMember<BytecodeArray, kBytecodeArrayTrustedPointerTag>",
        }),
        class!(CallSiteInfo, Struct, "dispatch", {
            code_object: "const TrustedPointerMember<Union<Code, BytecodeArray>, kCodeObjectTagRange>" = "TrustedPointerMember<UnionOf<Code, BytecodeArray>, kCodeObjectTagRange>",
            receiver_or_instance: "const TaggedMember<JSAny>",
            function: "const TaggedMember<Union<JSFunction, Smi>>" = "TaggedMember<UnionOf<JSFunction, Smi>>",
            code_offset_or_source_position: "TaggedMember<Smi>",
            flags: "SmiBitFieldMember<Flags>" = "CallSiteInfo::Flags {IsWasmBit: bool 0 1, IsStrictBit: bool 1 1, IsConstructorBit: bool 2 1, \
                IsAsyncBit: bool 3 1, IsBuiltinBit: bool 4 1, IsSourcePositionComputedBit: bool 5 1, IsDeferredBaselineFrameBit: bool 6 1}",
        }),
        class!(ClassBoilerplate, Struct, "dispatch", {
            arguments_count: "const TaggedMember<Smi>",
            static_properties_template: "const TaggedMember<Object>",
            static_elements_template: "const TaggedMember<Object>",
            static_computed_properties: "const TaggedMember<FixedArray>",
            instance_properties_template: "const TaggedMember<Object>",
            instance_elements_template: "const TaggedMember<Object>",
            instance_computed_properties: "const TaggedMember<FixedArray>",
        }),
        class!(ClassPositions, Struct, "", {
            start: "const TaggedMember<Smi>",
            end: "const TaggedMember<Smi>",
        }),
        class!(CodeWrapper, Struct, "", {
            code: "TrustedPointerMember<Code, kCodeTrustedPointerTag>",
        }),
        class!(DataHandler, Struct, "abstract" # "NO_TAIL", {
            smi_handler: "TaggedMember<UnionOf<Smi, Code>>",
            validity_cell: "TaggedMember<UnionOf<Smi, Cell>>",
            [.flexible_array_member_data]: "TaggedMember<MaybeObject>" # "NAME(data)",
        }),
        class!(LoadHandler, DataHandler, "", {}),
        class!(StoreHandler, DataHandler, "", {}),
        class!(DebugScriptScopeInfo, Struct, "dispatch", {
            numeric_data: "const TaggedMember<ByteArray>",
            string_table: "const TaggedMember<FixedArray>",
        }),
        class!(EnumCache, Struct, "dispatch", {
            keys: "TaggedMember<FixedArray>",
            indices: "TaggedMember<FixedArray>",
        }),
        class!(ErrorStackData, Struct, "dispatch", {
            raw_data_for_call_site_infos_or_formatted_stack: "TaggedMember<UnionOf<FixedArray, JSAny>>",
            stack_trace: "const TaggedMember<StackTraceInfo>",
        }),
        class!(FeedbackCell, Struct, "dispatch", {
            value: "TaggedMember<Value>" = "TaggedMember<UnionOf<Undefined, FeedbackVector, ClosureFeedbackCellArray>>",
            dispatch_handle: "JSDispatchHandleMember",
            interrupt_budget: "int32_t",
        }),
        class!(ForInEnumeratorHolder, Struct, "dispatch", {
            enum_cache_map: "const TaggedMember<Map>",
            named_keys: "const TaggedMember<FixedArray>",
            elements_length: "const TaggedMember<Smi>",
            cache_length: "const TaggedMember<Smi>",
        }),
        class!(FunctionTemplateRareData, Struct, "dispatch", {
            prototype_template: "TaggedMember<UnionOf<Undefined, ObjectTemplateInfo>>",
            prototype_provider_template: "TaggedMember<UnionOf<Undefined, FunctionTemplateInfo>>",
            parent_template: "TaggedMember<UnionOf<Undefined, FunctionTemplateInfo>>",
            named_property_handler: "TaggedMember<UnionOf<Undefined, InterceptorInfo>>",
            indexed_property_handler: "TaggedMember<UnionOf<Undefined, InterceptorInfo>>",
            instance_template: "TaggedMember<UnionOf<Undefined, ObjectTemplateInfo>>",
            instance_call_handler: "TaggedMember<UnionOf<Undefined, FunctionTemplateInfo>>",
            access_check_info: "TaggedMember<UnionOf<Undefined, AccessCheckInfo>>",
            c_function_overloads: "TaggedMember<FixedArray>",
        }),
        class!(Microtask, Struct, "abstract", {
            continuation_preserved_embedder_data: "const TaggedMember<Object>",
        }),
        class!(AsyncResumeTask, Microtask, "dispatch", {
            generator: "TaggedMember<JSGeneratorObject>",
            value: "TaggedMember<Object>",
            kind: "TaggedMember<Smi>",
        }),
        class!(CallableTask, Microtask, "dispatch", {
            callable: "const TaggedMember<JSReceiver>",
            context: "const TaggedMember<NativeContext>",
        }),
        class!(CallbackTask, Microtask, "dispatch", {
            callback: "const TaggedMember<Foreign>",
            data: "const TaggedMember<Object>",
        }),
        class!(PromiseReactionJobTask, Microtask, "abstract", {
            argument: "TaggedMember<Object>",
            context: "TaggedMember<Context>",
            handler: "TaggedMember<UnionOf<Undefined, JSGeneratorObject, JSCallable>>",
            promise_or_capability: "TaggedMember<UnionOf<JSPromise, PromiseCapability, Undefined>>",
        }),
        class!(PromiseFulfillReactionJobTask, PromiseReactionJobTask, "dispatch", {}),
        class!(PromiseRejectReactionJobTask, PromiseReactionJobTask, "dispatch", {}),
        class!(PromiseResolveThenableJobTask, Microtask, "dispatch", {
            context: "const TaggedMember<Context>",
            promise_to_resolve: "const TaggedMember<JSPromise>",
            thenable: "const TaggedMember<JSReceiver>",
            then: "const TaggedMember<JSReceiver>",
        }),
        class!(ModuleRequest, Struct, "dispatch", {
            specifier: "const TaggedMember<String>",
            import_attributes: "const TaggedMember<FixedArray>",
            flags: "const SmiBitFieldMember<Flags>" = "ModuleRequest::Flags {PhaseBits: ModuleImportPhase 0 2, PositionBits: uint32_t 2 29}",
        }),
        class!(PromiseCapability, Struct, "dispatch", {
            promise: "const TaggedMember<UnionOf<JSReceiver, Undefined>>",
            resolve: "const TaggedMember<JSAny>",
            reject: "const TaggedMember<JSAny>",
        }),
        class!(PromiseReaction, Struct, "dispatch", {
            continuation_preserved_embedder_data: "TaggedMember<Object>",
            next: "TaggedMember<UnionOf<PromiseReaction, Zero>>",
            reject_handler: "TaggedMember<UnionOf<Undefined, JSGeneratorObject, JSCallable>>",
            fulfill_handler: "TaggedMember<UnionOf<Undefined, JSGeneratorObject, JSCallable>>",
            promise_or_capability: "TaggedMember<UnionOf<JSPromise, PromiseCapability, Undefined>>",
        }),
        class!(PropertyDescriptorObject, Struct, "dispatch", {
            flags: "SmiBitFieldMember<Flags>" = "PropertyDescriptorObject::Flags {IsEnumerableBit: bool 0 1, HasEnumerableBit: bool 1 1, \
                IsConfigurableBit: bool 2 1, HasConfigurableBit: bool 3 1, IsWritableBit: bool 4 1, HasWritableBit: bool 5 1, HasValueBit: bool 6 1, \
                HasGetBit: bool 7 1, HasSetBit: bool 8 1}",
            value: "TaggedMember<UnionOf<JSAny, TheHole>>",
            get: "TaggedMember<UnionOf<FunctionTemplateInfo, JSAny, TheHole>>",
            set: "TaggedMember<UnionOf<FunctionTemplateInfo, JSAny, TheHole>>",
        }),
        class!(PrototypeInfo, Struct, "dispatch", {
            module_namespace: "TaggedMember<UnionOf<JSModuleNamespace, Undefined>>",
            prototype_users: "TaggedMember<UnionOf<WeakArrayList, Zero>>",
            prototype_chain_enum_cache: "TaggedMember<UnionOf<FixedArray, Zero, Undefined>>",
            registry_slot: "TaggedMember<Smi>",
            bit_field: "SmiBitFieldMember<Flags>" = "PrototypeInfo::Flags {ShouldBeFastBit: bool 0 1}",
            derived_maps: "TaggedMember<UnionOf<WeakArrayList, Undefined>>",
            prototype_shared_closure_info: "TaggedMember<UnionOf<PrototypeSharedClosureInfo, Undefined>>",
            cached_handler: "TaggedMember<UnionOf<LoadHandler, Zero>>[2]" # "EXTENT_NAME(kPrototypeInfoCachedHandlerCount)",
        }),
        class!(PrototypeSharedClosureInfo, Struct, "dispatch", {
            boilerplate_description: "const TaggedMember<ObjectBoilerplateDescription>",
            closure_feedback_cell_array: "const TaggedMember<ClosureFeedbackCellArray>",
            context: "const TaggedMember<Context>",
        }),
        class!(RegExpBoilerplateDescription, Struct, "dispatch", {
            data: "const TrustedPointerMember<RegExpData, kRegExpDataTrustedPointerTag>",
            flags: "const TaggedMember<Smi>" # "TYPE(SmiTagged<JSRegExpFlags>)",
        }),
        class!(RegExpDataWrapper, Struct, "dispatch", {
            data: "TrustedPointerMember<RegExpData, kRegExpDataTrustedPointerTag>",
        }),
        class!(Script, Struct, "dispatch", {
            source: "TaggedMember<UnionOf<String, Undefined>>",
            name: "TaggedMember<Object>",
            line_offset: "TaggedMember<Smi>",
            column_offset: "TaggedMember<Smi>",
            script_type: "TaggedMember<Smi>",
            line_ends: "TaggedMember<UnionOf<FixedArray, Smi>>",
            id: "TaggedMember<Smi>",
            eval_from_shared_or_wrapped_arguments: "TaggedMember<UnionOf<FixedArray, SharedFunctionInfo, Undefined>>",
            eval_from_position: "TaggedMember<UnionOf<Smi, CppGCManagedBase>>",
            eval_from_scope_info: "TaggedMember<UnionOf<ScopeInfo, Undefined>>",
            infos: "TaggedMember<UnionOf<WeakFixedArray, WeakArrayList>>",
            compiled_lazy_function_positions: "TaggedMember<UnionOf<ArrayList, Undefined>>",
            flags: "SmiBitFieldMember<Flags>" = "Script::Flags {CompilationKindBits: Script::CompilationKind 0 3, \
                CompilationStateBit: Script::CompilationState 3 1, IsReplModeBit: bool 4 1, OriginOptionsBits: int32_t 5 4, BreakOnEntryBit: bool 9 1, \
                ProduceCompileHintsBit: bool 10 1, DeserializedBit: bool 11 1, OuterLanguageModeBit: LanguageMode 12 1, IsEmbeddedBit: bool 13 1}",
            source_url: "TaggedMember<UnionOf<String, Undefined>>",
            source_mapping_url: "TaggedMember<Object>",
            debug_id: "TaggedMember<UnionOf<String, Undefined>>",
            host_defined_options: "TaggedMember<FixedArray>",
            source_hash: "TaggedMember<UnionOf<String, Undefined>>",
        }),
        class!(ScriptOrModule, Struct, "dispatch", {
            resource_name: "TaggedMember<Object>",
            host_defined_options: "TaggedMember<FixedArray>",
        }),
        class!(SourceTextModuleInfoEntry, Struct, "dispatch", {
            export_name: "const TaggedMember<UnionOf<String, Undefined>>",
            local_name: "const TaggedMember<UnionOf<String, Undefined>>",
            import_name: "const TaggedMember<UnionOf<String, Undefined>>",
            module_request: "const TaggedMember<Smi>",
            cell_index: "const TaggedMember<Smi>",
            beg_pos: "const TaggedMember<Smi>",
            end_pos: "const TaggedMember<Smi>",
        }),
        class!(StackFrameInfo, Struct, "dispatch", {
            shared_or_script: "TaggedMember<UnionOf<SharedFunctionInfo, Script>>",
            function_name: "const TaggedMember<String>",
            flags: "const SmiBitFieldMember<Flags>" = "StackFrameInfo::Flags {IsConstructorBit: bool 0 1}",
            bytecode_offset_or_source_position: "TaggedMember<Smi>",
        }),
        class!(StackTraceInfo, Struct, "dispatch", {
            id: "const TaggedMember<Smi>",
            frames: "const TaggedMember<FixedArray>",
        }),
        class!(TemplateObjectDescription, Struct, "dispatch", {
            raw_strings: "const TaggedMember<FixedArray>",
            cooked_strings: "const TaggedMember<FixedArray>",
        }),
        class!(Tuple2, Struct, "", {
            value1: "TaggedMember<Object>",
            value2: "TaggedMember<Object>",
        }),
        class!(WasmExceptionTag, Struct, "dispatch", {
            index: "const TaggedMember<Smi>",
        }),
        class!(SwissNameDictionary, HeapObject, "dispatch" # "NO_TAIL", {
            hash: "uint32_t",
            capacity: "uint32_t" # "CONST",
            meta_table: "TaggedMember<ByteArray>",
            [.flexible_array_member_data]: "TaggedMember<Object>" # "NAME(data_table)",
        }),
        class!(TemplateInfo, HeapObject, "abstract", {
            template_info_flags: "SmiBitFieldMember<Flags>" = "TemplateInfo::Flags {IsCacheableBit: bool 0 1, ShouldPromoteToReadOnlyBit: bool 1 1, \
                SerialNumberBits: uint32_t 2 29}",
        }),
        class!(DictionaryTemplateInfo, TemplateInfo, "dispatch", {
            property_names: "TaggedMember<FixedArray>",
        }),
        class!(TemplateInfoWithProperties, TemplateInfo, "abstract", {
            number_of_properties: "TaggedMember<Smi>",
            property_list: "TaggedMember<UnionOf<ArrayList, Undefined>>",
            property_accessors: "TaggedMember<UnionOf<ArrayList, Undefined>>",
        }),
        class!(FunctionTemplateInfo, TemplateInfoWithProperties, "dispatch", {
            class_name: "TaggedMember<UnionOf<String, Undefined>>",
            interface_name: "TaggedMember<UnionOf<String, Undefined>>",
            signature: "TaggedMember<UnionOf<FunctionTemplateInfo, Undefined>>",
            rare_data: "TaggedMember<UnionOf<FunctionTemplateRareData, Undefined>>" # "ACQ_REL",
            shared_function_info: "TaggedMember<UnionOf<SharedFunctionInfo, Undefined>>",
            cached_property_name: "TaggedMember<Object>",
            callback_data: "TaggedMember<Object>" # "ACQ_REL",
            flag: "std::atomic<Flags>" = "FunctionTemplateInfo::Flags {IsObjectTemplateCallHandlerBit: bool 0 1, HasSideEffectsBit: bool 1 1, \
                UndetectableBit: bool 2 1, NeedsAccessCheckBit: bool 3 1, ReadOnlyPrototypeBit: bool 4 1, RemovePrototypeBit: bool 5 1, \
                AcceptAnyReceiverBit: bool 6 1, PublishedBit: bool 7 1, AllowedReceiverInstanceTypeRangeStartBits: InstanceType 8 12, \
                AllowedReceiverInstanceTypeRangeEndBits: InstanceType 20 12}",
            length: "int16_t",
            instance_type: "InstanceType" = "enum InstanceType: uint16_t",
            exception_context: "uint32_t",
            callback: "ExternalPointerMember<kFunctionTemplateInfoCallbackTag>",
        }),
        class!(ObjectTemplateInfo, TemplateInfoWithProperties, "dispatch", {
            constructor: "TaggedMember<UnionOf<FunctionTemplateInfo, Undefined>>",
            data: "SmiBitFieldMember<Flags>" = "ObjectTemplateInfo::Flags {IsImmutablePrototypeBit: bool 0 1, IsCodeKindBit: bool 1 1, \
                EmbedderFieldCountBits: int32_t 2 28}",
        }),
        class!(TrustedObject, HeapObject, "abstract", {}),
        class!(ExposedTrustedObject, TrustedObject, "abstract", {
            self_trusted_pointer: "std::atomic<TrustedPointerHandle>",
        }),
        class!(BytecodeArray, ExposedTrustedObject, "dispatch" # "TAIL_LENGTH(length)", {
            length: "TaggedMember<Smi>" # "CONST",
            wrapper: "TaggedMember<BytecodeWrapper>",
            source_position_table: "ProtectedTaggedMember<UnionOf<TrustedByteArray, Smi>>",
            handler_table: "ProtectedTaggedMember<TrustedByteArray>",
            constant_pool: "ProtectedTaggedMember<TrustedFixedArray>",
            frame_size: "int32_t",
            parameter_size: "uint16_t",
            max_arguments: "uint16_t",
            incoming_new_target_or_generator_register: "int32_t",
            [.flexible_array_member_data]: "uint8_t" # "NAME(bytes)",
        }),
        class!(Code, ExposedTrustedObject, "", {}),
        class!(DebugInfo, ExposedTrustedObject, "dispatch", {
            shared: "TaggedMember<SharedFunctionInfo>",
            debugger_hints: "SmiBitFieldMember<DebuggerHints>" = "DebugInfo::DebuggerHints {SideEffectStateBits: int32_t 0 2, \
                DebugIsBlackboxedBit: bool 2 1, ComputedDebugIsBlackboxedBit: bool 3 1, DebuggingIdBits: int32_t 4 20}",
            break_points: "TaggedMember<FixedArray>",
            flags: "SmiBitFieldMember<Flags>" = "DebugInfo::Flags {HasBreakInfoBit: bool 0 1, PreparedForDebugExecutionBit: bool 1 1, \
                HasCoverageInfoBit: bool 2 1, BreakAtEntryBit: bool 3 1, CanBreakAtEntryBit: bool 4 1, DebugExecutionModeBit: bool 5 1, \
                DeoptimizedForBreakInfoBit: bool 6 1}" # "RELAXED",
            coverage_info: "TaggedMember<UnionOf<CoverageInfo, Undefined>>",
            original_bytecode_array: "ProtectedTaggedMember<UnionOf<BytecodeArray, Zero>>" # "TYPE(ProtectedPointer<BytecodeArray>)",
            debug_bytecode_array: "ProtectedTaggedMember<UnionOf<BytecodeArray, Zero>>" # "TYPE(ProtectedPointer<BytecodeArray>)",
        }),
        class!(InterpreterData, ExposedTrustedObject, "dispatch", {
            bytecode_array: "ProtectedTaggedMember<BytecodeArray>",
            interpreter_trampoline: "ProtectedTaggedMember<Code>",
        }),
        class!(RegExpData, ExposedTrustedObject, "dispatch", {
            type_tag: "TaggedMember<Smi>",
            original_source: "TaggedMember<String>",
            escaped_source: "TaggedMember<String>",
            flags: "TaggedMember<Smi>",
            wrapper: "TaggedMember<RegExpDataWrapper>",
            quick_check_mask: "uint32_t",
            quick_check_value: "uint32_t",
            quick_check_reject_bitset: "uint32_t[8]",
            internal_flags: "uint32_t",
        }),
        class!(AtomRegExpData, RegExpData, "dispatch", {
            pattern: "TaggedMember<String>",
        }),
        class!(IrRegExpData, RegExpData, "dispatch", {
            latin1_bytecode: "ProtectedTaggedMember<TrustedByteArray>",
            uc16_bytecode: "ProtectedTaggedMember<TrustedByteArray>",
            capture_name_map: "ProtectedTaggedMember<TrustedFixedArray>",
            latin1_code: "CodePointerMember",
            uc16_code: "CodePointerMember",
            max_register_count: "TaggedMember<Smi>",
            capture_count: "TaggedMember<Smi>",
            ticks_until_tier_up: "TaggedMember<Smi>",
            backtrack_limit: "TaggedMember<Smi>",
            bit_field: "SmiBitFieldMember<Bits>" = "IrRegExpData::Bits {CanBeZeroLengthBit: bool 0 1, IsLinearExecutableBit: bool 1 1}",
        }),
        class!(UncompiledData, ExposedTrustedObject, "abstract", {
            inferred_name: "TaggedMember<String>",
            start_position: "int32_t",
            end_position: "int32_t",
        }),
        class!(UncompiledDataWithPreparseData, UncompiledData, "dispatch", {
            preparse_data: "TaggedMember<PreparseData>",
        }),
        class!(UncompiledDataWithPreparseDataAndJob, UncompiledDataWithPreparseData, "dispatch", {
            job_bytes: "Address",
        }),
        class!(UncompiledDataWithoutPreparseData, UncompiledData, "dispatch", {}),
        class!(UncompiledDataWithoutPreparseDataWithJob, UncompiledDataWithoutPreparseData, "dispatch", {
            job_bytes: "Address",
        }),
        class!(WasmDispatchTable, ExposedTrustedObject, "", {}),
        class!(WasmFunctionData, ExposedTrustedObject, "dispatch", {
            func_ref: "TaggedMember<WasmFuncRef>",
            js_promise_flags: "TaggedMember<Smi>",
            protected_internal: "ProtectedTaggedMember<WasmInternalFunction>",
        }),
        class!(WasmCapiFunctionData, WasmFunctionData, "dispatch", {
            embedder_data: "TaggedMember<CppGCManagedBase>",
        }),
        class!(WasmExportedFunctionData, WasmFunctionData, "dispatch", {
            protected_instance_data: "ProtectedTaggedMember<WasmTrustedInstanceData>",
            function_index: "TaggedMember<Smi>",
            wrapper_budget: "TaggedMember<Cell>",
            packed_args_size: "TaggedMember<Smi>",
            c_wrapper_code: "CodePointerMember",
        }),
        class!(WasmInternalFunction, ExposedTrustedObject, "dispatch", {
            protected_implicit_arg: "const ProtectedTaggedMember<UnionOf<WasmTrustedInstanceData, WasmImportData>>" # "CONST",
            external: "TaggedMember<UnionOf<JSFunction, Undefined>>",
            function_index: "const TaggedMember<Smi>" # "CONST",
            call_target: "const WasmCodePointer" = "struct WasmCodePointer" # "CONST",
            sig: "const UnalignedValueMember<Address>" # "CONST" # "TYPE(RawFunctionSigPtr)",
        }),
        class!(WasmSuspenderObject, ExposedTrustedObject, "dispatch", {
            stack: "UnalignedValueMember<Address>",
            parent: "ProtectedTaggedMember<WasmSuspenderObject>",
            promise: "TaggedMember<UnionOf<JSPromise, Undefined>>",
            resume: "TaggedMember<UnionOf<JSObject, Undefined>>",
            reject: "TaggedMember<UnionOf<JSObject, Undefined>>",
        }),
        class!(WasmTrustedInstanceData, ExposedTrustedObject, "", {}),
        class!(InstructionStream, TrustedObject, "", {}),
        class!(SharedFunctionInfoWrapper, TrustedObject, "dispatch", {
            shared_info: "TaggedMember<SharedFunctionInfo>",
        }),
        class!(TrustedFixedArrayBase, TrustedObject, "abstract", {
            length: "uint32_t" # "CONST",
        }),
        class!(ProtectedFixedArray, TrustedFixedArrayBase, "dispatch" # "TAIL_LENGTH(length)", {
            [.flexible_array_member_data]: "ElementMemberT" = "ProtectedTaggedMember<UnionOf<TrustedObject, Smi>>" # "NAME(objects)",
        }),
        class!(DeoptimizationData, ProtectedFixedArray, "no_type", {}),
        class!(ProtectedWeakFixedArray, TrustedFixedArrayBase, "dispatch" # "TAIL_LENGTH(length)", {
            [.flexible_array_member_data]: "ElementMemberT" = "ProtectedTaggedMember<UnionOf<TrustedObject, Weak<TrustedObject>, Smi>>" # "NAME(objects)",
        }),
        class!(TrustedByteArray, TrustedFixedArrayBase, "dispatch" # "TAIL_LENGTH(length)", {
            [.flexible_array_member_data]: "uint8_t" # "NAME(values)",
        }),
        class!(DeoptimizationFrameTranslation, TrustedByteArray, "no_type", {}),
        class!(TrustedFixedAddressArray, TrustedByteArray, "reuse_parent", {}),
        class!(TrustedFixedArray, TrustedFixedArrayBase, "dispatch" # "TAIL_LENGTH(length)", {
            [.flexible_array_member_data]: "TaggedMember<Object>" # "NAME(objects)",
        }),
        class!(TrustedWeakFixedArray, TrustedFixedArrayBase, "dispatch" # "TAIL_LENGTH(length)", {
            [.flexible_array_member_data]: "TaggedMember<MaybeObject>" # "NAME(objects)",
        }),
        class!(DeoptimizationLiteralArray, TrustedWeakFixedArray, "no_type", {}),
        class!(TrustedForeign, TrustedObject, "dispatch", {
            foreign_address: "UnalignedValueMember<Address>",
        }),
        class!(WasmDispatchTableForImports, TrustedObject, "", {}),
        class!(WasmImportData, TrustedObject, "dispatch", {
            protected_importing_instance_data: "ProtectedTaggedMember<WasmTrustedInstanceData>",
            native_context: "TaggedMember<NativeContext>",
            callable: "TaggedMember<UnionOf<JSReceiver, Undefined>>",
            wrapper_budget: "TaggedMember<Cell>",
            sig: "UnalignedValueMember<Address>" # "TYPE(RawFunctionSigPtr)",
            bit_field: "uint32_t",
        }),
        class!(TurbofanType, HeapObject, "abstract", {}),
        class!(TurbofanBitsetType, TurbofanType, "dispatch", {
            bitset_low: "TurbofanTypeLowBits" = "TurbofanTypeLowBits {UnusedPaddingField1Bit: bool 0 1, OtherUnsigned31Bit: bool 1 1, \
                OtherUnsigned32Bit: bool 2 1, OtherSigned32Bit: bool 3 1, OtherNumberBit: bool 4 1, OtherStringBit: bool 5 1, Negative31Bit: bool 6 1, \
                NullBit: bool 7 1, UndefinedBit: bool 8 1, BooleanBit: bool 9 1, Unsigned30Bit: bool 10 1, MinusZeroBit: bool 11 1, NanBit: bool 12 1, \
                SymbolBit: bool 13 1, InternalizedStringBit: bool 14 1, OtherCallableBit: bool 15 1, OtherObjectBit: bool 16 1, \
                OtherUndetectableBit: bool 17 1, CallableProxyBit: bool 18 1, OtherProxyBit: bool 19 1, CallableFunctionBit: bool 20 1, \
                ClassConstructorBit: bool 21 1, BoundFunctionBit: bool 22 1, OtherInternalBit: bool 23 1, ExternalPointerBit: bool 24 1, \
                ArrayBit: bool 25 1, UnsignedBigInt63Bit: bool 26 1, OtherUnsignedBigInt64Bit: bool 27 1, NegativeBigInt63Bit: bool 28 1, \
                OtherBigIntBit: bool 29 1, WasmObjectBit: bool 30 1, SandboxedPointerBit: bool 31 1}",
            bitset_high: "TurbofanTypeHighBits" = "TurbofanTypeHighBits {MachineBit: bool 0 1, HoleBit: bool 1 1, StringWrapperBit: bool 2 1, \
                TypedArrayBit: bool 3 1}",
        }),
        class!(TurbofanHeapConstantType, TurbofanType, "dispatch", {
            constant: "TaggedMember<HeapObject>",
        }),
        class!(TurbofanOtherNumberConstantType, TurbofanType, "dispatch", {
            constant: "UnalignedDoubleMember",
        }),
        class!(TurbofanRangeType, TurbofanType, "dispatch", {
            min: "UnalignedDoubleMember",
            max: "UnalignedDoubleMember",
        }),
        class!(TurbofanUnionType, TurbofanType, "dispatch", {
            type1: "TaggedMember<TurbofanType>",
            type2: "TaggedMember<TurbofanType>",
        }),
        class!(TurboshaftType, HeapObject, "abstract", {}),
        class!(TurboshaftFloat64Type, TurboshaftType, "abstract", {
            special_values: "TurboshaftFloatSpecialValues" = "TurboshaftFloatSpecialValues {NanBit: bool 0 1, MinusZeroBit: bool 1 1, \
                UnusedBits: uint32_t 2 30}",
        }),
        class!(TurboshaftFloat64RangeType, TurboshaftFloat64Type, "dispatch", {
            _padding: "uint32_t",
            min: "UnalignedDoubleMember",
            max: "UnalignedDoubleMember",
        }),
        class!(TurboshaftFloat64SetType, TurboshaftFloat64Type, "dispatch" # "TAIL_LENGTH(set_size)", {
            set_size: "uint32_t" # "CONST",
            [.flexible_array_member_data]: "UnalignedDoubleMember" # "NAME(elements)",
        }),
        class!(TurboshaftWord32Type, TurboshaftType, "abstract", {}),
        class!(TurboshaftWord32RangeType, TurboshaftWord32Type, "dispatch", {
            from: "uint32_t",
            to: "uint32_t",
        }),
        class!(TurboshaftWord32SetType, TurboshaftWord32Type, "dispatch" # "TAIL_LENGTH(set_size)", {
            set_size: "uint32_t" # "CONST",
            [.flexible_array_member_data]: "uint32_t" # "NAME(elements)",
        }),
        class!(TurboshaftWord64Type, TurboshaftType, "abstract", {}),
        class!(TurboshaftWord64RangeType, TurboshaftWord64Type, "dispatch", {
            from_high: "uint32_t",
            from_low: "uint32_t",
            to_high: "uint32_t",
            to_low: "uint32_t",
        }),
        class!(TurboshaftWord64SetType, TurboshaftWord64Type, "dispatch" # "TAIL_LENGTH(Convert<intptr>(set_size) * 2)", {
            set_size: "uint32_t" # "CONST",
            [.flexible_array_member_data]: "uint32_t" # "NAME(elements)",
        }),
        class!(UninitializedHeapNumber, HeapObject, "dispatch", {
            value: "UnalignedDoubleMember",
        }),
        class!(WasmContinuationObject, HeapObject, "dispatch", {
            stack_obj: "TaggedMember<WasmStackObject>",
        }),
        class!(WasmFastApiCallData, HeapObject, "dispatch", {
            signature: "TaggedMember<HeapObject>",
            callback_data: "TaggedMember<Object>",
            cached_map: "TaggedMember<UnionOf<Null, Weak<Map>>>",
        }),
        class!(WasmFuncRef, HeapObject, "dispatch", {
            trusted_internal: "TrustedPointerMember<WasmInternalFunction, kWasmInternalFunctionTrustedPointerTag>" # "CONST",
        }),
        class!(WasmNull, HeapObject, "no_checker", {}),
        class!(WasmResumeData, HeapObject, "dispatch", {
            trusted_suspender: "TrustedPointerMember<WasmSuspenderObject, kWasmSuspenderTrustedPointerTag>",
            on_resume: "TaggedMember<Smi>",
        }),
        class!(WasmStackObject, HeapObject, "dispatch", {
            stack: "ExternalPointerMember<kWasmStackMemoryTag>",
        }),
        class!(WasmStringViewIter, HeapObject, "dispatch", {
            string: "TaggedMember<String>",
            offset: "uint32_t",
        }),
        class!(WasmTypeInfo, HeapObject, "dispatch" # "TAIL_LENGTH(supertypes_length)", {
            canonical_type: "uint32_t",
            canonical_element_type: "uint32_t",
            supertypes_length: "TaggedMember<Smi>" # "CONST",
            [.flexible_array_member_data]: "TaggedMember<Object>" # "NAME(supertypes)",
        }),
        class!(WeakArrayList, HeapObject, "dispatch" # "TAIL_LENGTH(capacity)", {
            capacity: "uint32_t" # "CONST",
            length: "uint32_t",
            [.flexible_array_member_data]: "TaggedMember<MaybeObject>" # "NAME(objects)",
        }),
        class!(DependentCode, WeakArrayList, "no_type", {}),
        class!(PrototypeUsers, WeakArrayList, "reuse_parent", {}),
        class!(WeakCell, HeapObject, "dispatch", {
            finalization_registry: "TaggedMember<JSFinalizationRegistry>",
            holdings: "TaggedMember<JSAny>",
            target: "TaggedMember<UnionOf<Symbol, JSReceiver, Undefined>>",
            unregister_token: "TaggedMember<UnionOf<Symbol, JSReceiver, Undefined>>",
            prev: "TaggedMember<UnionOf<WeakCell, Undefined>>",
            next: "TaggedMember<UnionOf<WeakCell, Undefined>>",
            key_list_prev: "TaggedMember<UnionOf<WeakCell, Undefined>>",
            key_list_next: "TaggedMember<UnionOf<WeakCell, Undefined>>",
        }),
    ]
}
