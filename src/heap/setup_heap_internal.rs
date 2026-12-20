// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/setup-heap-internal.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::SMI_MIN_VALUE;
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_script::UnboundScript;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::optional;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::opaque::ClearFreedMemoryModeTag;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_22, BIT_FIELD_SHIFT_29, BitFieldBool22, BitFieldI32_0_10, BitFieldI32_29,
};
use crate::src::base::logging::{check_eq_3, check_lt, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{Vector, one_byte_vector_with_length};
use crate::src::builtins::accessors::Accessors;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::copies::src::base::logging::cmp_eq_impl;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::common::globals::{
    ADAPT, AllocationAlignment, AllocationHint, AllocationType, HOLE_NAN_INT64, INITIAL_GC_EPOCH, InterceptorKind,
    LanguageMode, MAX_SAFE_INTEGER, MAX_UINT32, MinimumCapacity, PREALLOCATED_NUMBER_STRING_TABLE_SIZE, RELAXED_STORE,
    SYSTEM_POINTER_SIZE, ScriptEventType, TAGGED_SIZE, UNDEFINED_NAN_INT64,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandleUndefinedString, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_allocator::{AllocationRetryMode, HeapAllocator};
use crate::src::heap::new_spaces::NewSpaceVtable;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::init::setup_isolate::SetupIsolateDelegate;
use crate::src::numbers::conversions::int_to_string_view;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{cast, unchecked_cast, unchecked_cast_2, unchecked_cast_heap_object};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{ContextCell, ContextField};
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache, FastIterableState};
use crate::src::objects::dictionary::{NameDictionary, NumberDictionary, NumberDictionaryShape};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata};
use crate::src::objects::fixed_array::{
    ArrayList, DEFAULT_MODE, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase,
    TaggedArrayBaseArrayList, TaggedArrayBaseWeakArrayList, TrustedFixedArray, TrustedWeakFixedArray, WeakArrayList,
    WeakFixedArray,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase, TrustedByteArray};
use crate::src::objects::foreign::{Foreign, TrustedForeign};
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::{HashTable, RegisteredSymbolTable, RegisteredSymbolTableShape};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::hole::{
    ArgumentsMarker, BasicBlockCountersMarker, ExceptionHole, HashTableHole, Hole, OptimizedOut, PromiseHole,
    PropertyCellHole, SelfReferenceMarker, StaleRegister, TdzHole, TerminationException, TheHole, UninitializedHole,
};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_objects::{JSExternalObject, JSMessageObject};
use crate::src::objects::js_regexp::{AtomRegExpData, IrRegExpData, RegExpData};
use crate::src::objects::js_weak_refs::WeakCell;
use crate::src::objects::literal_objects::{ArrayBoilerplateDescription, ObjectBoilerplateDescription};
use crate::src::objects::lookup_cache::DescriptorLookupCache;
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::map::{Map, MapBits1, MapBits2, MapBits3};
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::objects::{Object, VARIABLE_SIZE_SENTINEL, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, False, Null, Oddball, True, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::INVALID_ENUM_CACHE_SENTINEL;
use crate::src::objects::scope_info::{ScopeInfo, ScopeInfoFlags};
use crate::src::objects::script::{Script, ScriptType};
use crate::src::objects::shared_function_info::{
    InterpreterData, OnHeapBasicBlockProfilerData, SharedFunctionInfo, SharedFunctionInfoWrapper,
    UncompiledDataWithPreparseData, UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseData,
    UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::sort_state::SortState;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{
    ConsString, ExternalOneByteString, ExternalTwoByteString, InternalizedString, SeqOneByteString, SlicedString,
    String, ThinString, UncachedExternalString,
};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedNumber, TaggedObject, TaggedSmiUnionCell, TaggedSmiUnionMapTransitionArray,
    TaggedStringUnion,
};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::templates::{DictionaryTemplateInfo, FunctionTemplateInfo, ObjectTemplateInfo, TemplateInfo};
use crate::src::objects::turbofan_types::{
    TurbofanBitsetType, TurbofanHeapConstantType, TurbofanOtherNumberConstantType, TurbofanRangeType, TurbofanUnionType,
};
use crate::src::objects::turboshaft_types::{
    TurboshaftFloat64RangeType, TurboshaftWord32RangeType, TurboshaftWord64RangeType,
};
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionHeapObject};
use crate::src::regexp::regexp::{ResultsCache, ResultsCacheMatchGlobalAtom};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable};
use crate::src::wasm::value_type::WASM_FUNC_REF;
use crate::src::wasm::wasm_objects::{
    WasmCapiFunctionData, WasmContinuationObject, WasmExportedFunctionData, WasmFastApiCallData, WasmFuncRef,
    WasmImportData, WasmInternalFunction, WasmNull, WasmResumeData, WasmStackObject, WasmStringViewIter,
    WasmSuspenderObject, WasmTrustedInstanceData,
};

pub unsafe fn create_shared_function_info(
    isolate: *mut Isolate,
    builtin: Builtin,
    len: i32,
    kind: FunctionKind,
) -> DirectHandle<SharedFunctionInfo> {
    let shared = DirectHandle::<SharedFunctionInfo>::from_handle(Factory::new_shared_function_info_for_builtin(
        Isolate::factory(isolate),
        MaybeDirectHandle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin,
        len,
        ADAPT,
        kind,
    ));
    SharedFunctionInfo::set_language_mode(shared.arrow().arrow().arrow(), LanguageMode::Strict);
    shared
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantStringInit {
    pub contents: basic_string_view<i8, CharTraitsI8>,
    pub index: RootIndex,
}

pub static IMPORTANT_CONSTANT_STRING_TABLE: rt::Const<initializer_list<ConstantStringInit>> =
    rt::Const::new(initializer_list::<ConstantStringInit> {
        __begin: IMPORTANT_CONSTANT_STRING_TABLE_VALUE.p() as *const ConstantStringInit,
        __size: 8,
    });

pub static IMPORTANT_CONSTANT_STRING_TABLE_VALUE: rt::Const<[ConstantStringInit; 8]> = rt::Const::new([
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kempty_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"prototype".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kprototype_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"name".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kname_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"length".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klength_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"enumerable".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kenumerable_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"configurable".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kconfigurable_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"value".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kvalue_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"writable".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kwritable_string,
    },
]);

pub static NOT_IMPORTANT_CONSTANT_STRING_TABLE: rt::Const<initializer_list<ConstantStringInit>> =
    rt::Const::new(initializer_list::<ConstantStringInit> {
        __begin: NOT_IMPORTANT_CONSTANT_STRING_TABLE_VALUE.p() as *const ConstantStringInit,
        __size: 715,
    });

pub static NOT_IMPORTANT_CONSTANT_STRING_TABLE_VALUE: rt::Const<[ConstantStringInit; 715]> = rt::Const::new([
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"adoptText".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kadoptText_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"approximatelySign".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kapproximatelySign_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"baseName".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kbaseName_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"accounting".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kaccounting_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"breakType".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kbreakType_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"calendars".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcalendars_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"cardinal".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcardinal_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"caseFirst".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcaseFirst_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"ceil".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kceil_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"compare".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcompare_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"collation".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcollation_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"collations".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcollations_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"compact".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcompact_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"compactDisplay".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcompactDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"currency".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcurrency_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"currencyDisplay".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcurrencyDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"currencySign".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcurrencySign_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"dateStyle".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdateStyle_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"dateTimeField".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdateTimeField_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"dayPeriod".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdayPeriod_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"daysDisplay".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdaysDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"decimal".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdecimal_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"dialect".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdialect_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"digital".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdigital_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"endRange".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kendRange_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"engineering".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kengineering_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"exceptZero".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kexceptZero_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"expand".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kexpand_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"exponentInteger".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kexponentInteger_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"exponentMinusSign".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kexponentMinusSign_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"exponentSeparator".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kexponentSeparator_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"fallback".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kfallback_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"first".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kfirst_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"firstDay".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kfirstDay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"firstDayOfWeek".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kfirstDayOfWeek_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"floor".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kfloor_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"format".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kformat_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"formatMatcher".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kformatMatcher_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"fraction".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kfraction_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"fractionalDigits".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kfractionalDigits_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"fractionalSecond".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kfractionalSecond_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"full".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kfull_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"granularity".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kgranularity_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"grapheme".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kgrapheme_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"group".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kgroup_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"h11".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kh11_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"h12".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kh12_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"h23".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kh23_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"h24".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kh24_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"halfCeil".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::khalfCeil_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"halfEven".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::khalfEven_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"halfExpand".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::khalfExpand_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"halfFloor".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::khalfFloor_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"halfTrunc".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::khalfTrunc_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"hour12".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::khour12_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"hourCycle".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::khourCycle_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"hourCycles".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::khourCycles_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"hoursDisplay".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::khoursDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"ideo".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kideo_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"ignorePunctuation".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kignorePunctuation_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Invalid Date".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Invalid_Date_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"integer".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kinteger_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"isWordLike".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kisWordLike_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"kana".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kkana_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"language".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klanguage_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"languageDisplay".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klanguageDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"lessPrecision".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klessPrecision_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"letter".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kletter_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"list".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klist_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"literal".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kliteral_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"locale".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klocale_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"localeMatcher".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klocaleMatcher_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"loose".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kloose_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"lower".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klower_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"ltr".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kltr_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"maximumFractionDigits".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmaximumFractionDigits_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"maximumSignificantDigits".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmaximumSignificantDigits_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"microsecondsDisplay".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmicrosecondsDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"millisecondsDisplay".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmillisecondsDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"min2".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmin2_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"minimalDays".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kminimalDays_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"minimumFractionDigits".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kminimumFractionDigits_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"minimumIntegerDigits".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kminimumIntegerDigits_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"minimumSignificantDigits".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kminimumSignificantDigits_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"-0".as_ptr(),
            __size: 2,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kminus_0,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"minusSign".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kminusSign_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"minutesDisplay".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kminutesDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"monthsDisplay".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmonthsDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"morePrecision".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmorePrecision_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"nan".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knan_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"nanosecondsDisplay".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knanosecondsDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"narrowSymbol".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knarrowSymbol_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"negative".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knegative_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"never".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knever_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"none".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knone_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"notation".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knotation_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"normal".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knormal_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"numberingSystem".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knumberingSystem_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"numberingSystems".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knumberingSystems_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"numeric".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knumeric_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"ordinal".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kordinal_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"percentSign".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kpercentSign_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"plusSign".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kplusSign_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"quarter".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kquarter_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"region".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kregion_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"relatedYear".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::krelatedYear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"roundingPriority".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kroundingPriority_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"rtl".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::krtl_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"scientific".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kscientific_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"secondsDisplay".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksecondsDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"segment".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksegment_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Segment Iterator".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::SegmentIterator_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Segments".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Segments_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"sensitivity".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksensitivity_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"sep".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksep_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"shared".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kshared_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"signDisplay".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksignDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"standard".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kstandard_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"startRange".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kstartRange_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"strict".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kstrict_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"stripIfInteger".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kstripIfInteger_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"style".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kstyle_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"term".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kterm_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"textInfo".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ktextInfo_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"timeStyle".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ktimeStyle_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"timeZones".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ktimeZones_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"trailingZeroDisplay".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ktrailingZeroDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"trunc".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ktrunc_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"2-digit".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ktwo_digit_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"type".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ktype_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"unknown".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kunknown_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"upper".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kupper_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"usage".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kusage_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"useGrouping".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kuseGrouping_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"unitDisplay".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kunitDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"variants".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kvariants_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"weekday".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kweekday_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"weekend".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kweekend_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"weeksDisplay".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kweeksDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"weekInfo".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kweekInfo_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"yearName".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kyearName_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"yearsDisplay".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kyearsDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: b"\0\0".as_ptr() as *const i8,
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_nul_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x01".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_soh_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x02".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_stx_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x03".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_etx_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x04".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_eot_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x05".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_enq_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x06".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_ack_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x07".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_bel_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x08".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_bs_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\t".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_ht_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\n".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_lf_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x0b".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_vt_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x0c".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_ff_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\r".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_cr_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x0e".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_so_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x0f".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_si_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x10".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_dle_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x11".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_dc1_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x12".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_dc2_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x13".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_dc3_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x14".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_dc4_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x15".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_nak_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x16".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_syn_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x17".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_etb_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x18".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_can_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x19".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_em_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x1a".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_sub_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x1b".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_esc_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x1c".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_fs_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x1d".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_gs_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x1e".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_rs_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x1f".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_us_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c" ".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kspace_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"!".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kexclamation_mark_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\"".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdouble_quotes_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"#".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::khash_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"$".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdollar_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"%".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kpercent_sign_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"&".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kampersand_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"'".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksingle_quote_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"(".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kopen_parenthesis_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c")".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kclose_parenthesis_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"*".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kasterisk_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"+".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kplus_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c",".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcomma_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"-".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kminus_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c".".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdot_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"/".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kslash_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"0".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kzero_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"1".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kone_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"2".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ktwo_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"3".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kthree_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"4".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kfour_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"5".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kfive_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"6".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksix_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"7".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kseven_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"8".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::keight_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"9".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knine_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c":".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcolon_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c";".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksemicolon_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"<".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kless_than_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"=".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kequals_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c">".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kgreater_than_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"?".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kquestion_mark_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"@".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kat_sign_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"A".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::A_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"B".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::B_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"C".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::C_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"D".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::D_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"E".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::E_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"F".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::F_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"G".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::G_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"H".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::H_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"I".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::I_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"J".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::J_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"K".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::K_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"L".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::L_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"M".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::M_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"N".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::N_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"O".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::O_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"P".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::P_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Q".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Q_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"R".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::R_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"S".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::S_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"T".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::T_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"U".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::U_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"V".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::V_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"W".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::W_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"X".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::X_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Y".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Y_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Z".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Z_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"[".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kopen_bracket_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\\".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kbackslash_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"]".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kclose_bracket_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"^".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcaret_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"_".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kunderscore_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"`".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kbacktick_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"a".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ka_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"b".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kb_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"c".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kc_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"d".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kd_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"e".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ke_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"f".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kf_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"g".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kg_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"h".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kh_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"i".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ki_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"j".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kj_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"k".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kk_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"l".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kl_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"m".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::km_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"n".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kn_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"o".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ko_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"p".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kp_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"q".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kq_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"r".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kr_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"s".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ks_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"t".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kt_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"u".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ku_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"v".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kv_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"w".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kw_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"x".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kx_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"y".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ky_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"z".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kz_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"{".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kopen_brace_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"|".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kpipe_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"}".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kclose_brace_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"~".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ktilde_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x7f".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kascii_del_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x80".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_80_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x81".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_81_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x82".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_82_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x83".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_83_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x84".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_84_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x85".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_85_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x86".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_86_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x87".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_87_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x88".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_88_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x89".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_89_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x8a".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_8a_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x8b".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_8b_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x8c".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_8c_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x8d".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_8d_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x8e".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_8e_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x8f".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_8f_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x90".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_90_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x91".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_91_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x92".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_92_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x93".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_93_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x94".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_94_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x95".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_95_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x96".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_96_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x97".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_97_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x98".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_98_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x99".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_99_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x9a".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_9a_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x9b".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_9b_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x9c".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_9c_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x9d".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_9d_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x9e".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_9e_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\x9f".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_9f_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xa0".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_a0_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xa1".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_a1_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xa2".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_a2_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xa3".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_a3_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xa4".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_a4_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xa5".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_a5_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xa6".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_a6_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xa7".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_a7_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xa8".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_a8_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xa9".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_a9_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xaa".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_aa_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xab".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_ab_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xac".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_ac_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xad".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_ad_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xae".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_ae_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xaf".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_af_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xb0".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_b0_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xb1".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_b1_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xb2".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_b2_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xb3".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_b3_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xb4".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_b4_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xb5".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_b5_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xb6".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_b6_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xb7".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_b7_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xb8".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_b8_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xb9".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_b9_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xba".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_ba_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xbb".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_bb_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xbc".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_bc_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xbd".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_bd_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xbe".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_be_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xbf".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_bf_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xc0".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_c0_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xc1".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_c1_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xc2".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_c2_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xc3".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_c3_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xc4".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_c4_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xc5".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_c5_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xc6".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_c6_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xc7".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_c7_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xc8".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_c8_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xc9".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_c9_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xca".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_ca_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xcb".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_cb_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xcc".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_cc_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xcd".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_cd_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xce".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_ce_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xcf".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_cf_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xd0".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_d0_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xd1".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_d1_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xd2".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_d2_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xd3".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_d3_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xd4".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_d4_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xd5".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_d5_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xd6".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_d6_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xd7".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_d7_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xd8".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_d8_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xd9".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_d9_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xda".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_da_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xdb".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_db_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xdc".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_dc_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xdd".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_dd_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xde".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_de_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xdf".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_df_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xe0".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_e0_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xe1".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_e1_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xe2".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_e2_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xe3".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_e3_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xe4".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_e4_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xe5".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_e5_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xe6".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_e6_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xe7".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_e7_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xe8".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_e8_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xe9".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_e9_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xea".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_ea_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xeb".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_eb_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xec".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_ec_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xed".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_ed_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xee".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_ee_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xef".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_ef_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xf0".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_f0_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xf1".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_f1_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xf2".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_f2_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xf3".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_f3_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xf4".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_f4_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xf5".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_f5_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xf6".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_f6_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xf7".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_f7_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xf8".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_f8_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xf9".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_f9_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xfa".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_fa_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xfb".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_fb_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xfc".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_fc_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xfd".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_fd_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xfe".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_fe_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"\xff".as_ptr(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klatin1_ff_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"add".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kadd_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"AggregateError".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::AggregateError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"alphabet".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kalphabet_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"always".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kalways_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"anonymous".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kanonymous_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"apply".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kapply_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Arguments".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Arguments_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"arguments".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::karguments_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"[object Arguments]".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::karguments_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Array".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"[object Array]".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::karray_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"ArrayBuffer".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ArrayBuffer_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Array Iterator".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ArrayIterator_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"as".as_ptr(),
            __size: 2,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kas_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"assert".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kassert_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"async".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kasync_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"auto".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kauto_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"BigInt64Array".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::BigInt64Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"BigInt".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::BigInt_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"bigint".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kbigint_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"BigUint64Array".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::BigUint64Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"bind".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kbind_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"blank".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kblank_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Boolean".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Boolean_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"boolean".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kboolean_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"[object Boolean]".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kboolean_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"bound ".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kbound__string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"buffer".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kbuffer_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"byteLength".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kbyte_length_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"byteOffset".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kbyte_offset_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"calendar".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcalendar_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"calendarId".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcalendarId_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"calendarName".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcalendarName_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"callee".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcallee_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"caller".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcaller_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"cause".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcause_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"character".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcharacter_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"code".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcode_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"column".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcolumn_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"CompileError".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::CompileError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"<computed>".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcomputed_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"conjunction".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kconjunction_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"console".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kconsole_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"constrain".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kconstrain_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"construct".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kconstruct_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"current".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kcurrent_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Date".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Date_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"[object Date]".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdate_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"dateAdd".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdateAdd_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"dateFromFields".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdateFromFields_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"dateUntil".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdateUntil_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"day".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kday_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"dayOfWeek".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdayOfWeek_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"dayOfYear".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdayOfYear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"days".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdays_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"daysInMonth".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdaysInMonth_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"daysInWeek".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdaysInWeek_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"daysInYear".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdaysInYear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"default".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdefault_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"defer".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdefer_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Deferred Module".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Deferred_Module_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"defineProperty".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdefineProperty_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"deleteProperty".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdeleteProperty_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"detached".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdetached_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"direction".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdirection_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"disambiguation".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdisambiguation_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"disjunction".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdisjunction_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"disposed".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdisposed_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"done".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdone_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c".brand".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdot_brand_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c".catch".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdot_catch_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c".default".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdot_default_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c".for".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdot_for_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c".generator_object".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdot_generator_object_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c".home_object".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdot_home_object_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c".new.target".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdot_new_target_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c".repl_result".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdot_repl_result_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c".result".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdot_result_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c".static_home_object".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdot_static_home_object_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c".switch_tag".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdot_switch_tag_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c".this_function".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdot_this_function_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"dotAll".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kdotAll_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"element".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kelement_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"epochMilliseconds".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kepochMilliseconds_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"epochNanoseconds".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kepochNanoseconds_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"era".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kera_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"eraYear".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::keraYear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Error".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Error_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"error".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kerror_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"[object Error]".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kerror_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"errors".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kerrors_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"eval".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::keval_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"EvalError".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::EvalError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"exception".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kexception_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"exec".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kexec_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"false".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kfalse_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"fields".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kfields_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"FinalizationRegistry".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::FinalizationRegistry_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kflags_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Float16Array".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Float16Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Float32Array".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Float32Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Float64Array".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Float64Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"fractionalSecondDigits".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kfractionalSecondDigits_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"from".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kfrom_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"function () { [native code] }".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kfunction_native_code_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Function.prototype.apply".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Function_prototype_apply_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Function.prototype.call".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Function_prototype_call_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Function".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Function_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"function".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kfunction_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"[object Function]".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kfunction_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Generator".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Generator_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"get ".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kget_space_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"get".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kget_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"getOffsetNanosecondsFor".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kgetOffsetNanosecondsFor_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"getOwnPropertyDescriptor".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kgetOwnPropertyDescriptor_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"getPossibleInstantsFor".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kgetPossibleInstantsFor_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"getPrototypeOf".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kgetPrototypeOf_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"getTimeZoneTransition".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kgetTimeZoneTransition_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"global".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kglobal_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"globalThis".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kglobalThis_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"groups".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kgroups_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"growable".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kgrowable_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"has".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::khas_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"hasIndices".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::khasIndices_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"hour".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::khour_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"hours".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::khours_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"hoursInDay".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::khoursInDay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"id".as_ptr(),
            __size: 2,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kid_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"ignoreCase".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kignoreCase_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"illegal access".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::killegal_access_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"illegal argument".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::killegal_argument_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"immutable".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kimmutable_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"index".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kindex_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"indices".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kindices_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Infinity".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Infinity_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"infinity".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kinfinity_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"inLeapYear".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kinLeapYear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"input".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kinput_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"<instance_members_initializer>".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kinstance_members_initializer_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Int16Array".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Int16Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Int32Array".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Int32Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Int8Array".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Int8Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"isExtensible".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kisExtensible_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"iso8601".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kiso8601_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"isoDay".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kisoDay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"isoHour".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kisoHour_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"isoMicrosecond".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kisoMicrosecond_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"isoMillisecond".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kisoMillisecond_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"isoMinute".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kisoMinute_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"isoMonth".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kisoMonth_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"isoNanosecond".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kisoNanosecond_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"isoSecond".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kisoSecond_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"isoYear".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kisoYear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Iterator".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Iterator_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"jsMemoryEstimate".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kjsMemoryEstimate_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"jsMemoryRange".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kjsMemoryRange_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"keys".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kkeys_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"largestUnit".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klargestUnit_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"lastChunkHandling".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klast_chunk_handling_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"lastIndex".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klastIndex_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"let".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klet_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"line".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kline_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"linear".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klinear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"LinkError".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::LinkError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"long".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::klong_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Map".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Map_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Map Iterator".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::MapIterator_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"maxByteLength".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmax_byte_length_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"medium".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmedium_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"mergeFields".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmergeFields_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"message".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmessage_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"meta".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmeta_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"microsecond".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmicrosecond_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"microseconds".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmicroseconds_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"millisecond".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmillisecond_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"milliseconds".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmilliseconds_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"-Infinity".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kminus_Infinity_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"minute".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kminute_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"minutes".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kminutes_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Module".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Module_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"month".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmonth_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"monthCode".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmonthCode_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"monthDayFromFields".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmonthDayFromFields_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"months".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmonths_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"monthsInYear".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmonthsInYear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"multiline".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kmultiline_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"NaN".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::NaN_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"nanosecond".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knanosecond_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"nanoseconds".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knanoseconds_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"narrow".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knarrow_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"native".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knative_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"NFC".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::NFC_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"NFD".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::NFD_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"NFKC".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::NFKC_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"NFKD".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::NFKD_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"not-equal".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knot_equal_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"null".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knull_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"[object Null]".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knull_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Number".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Number_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"number".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knumber_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"[object Number]".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::knumber_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Object.prototype".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Object_prototype_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Object".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Object_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"object".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kobject_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"[object Object]".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kobject_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"offset".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::koffset_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"offsetNanoseconds".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::koffsetNanoseconds_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"ok".as_ptr(),
            __size: 2,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kok_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"other".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kother_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"overflow".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::koverflow_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"ownKeys".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kownKeys_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"percent".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kpercent_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"plainDate".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kplainDate_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"plainTime".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kplainTime_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"position".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kposition_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"preventExtensions".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kpreventExtensions_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"#constructor".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kprivate_constructor_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Promise".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Promise_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"promise".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kpromise_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"__proto__".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kproto_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"proxy".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kproxy_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Proxy".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Proxy_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"(?:)".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kquery_colon_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"RangeError".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::RangeError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"rawJSON".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kraw_json_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"raw".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kraw_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"read".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kread_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"ReferenceError".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ReferenceError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Reflect.get".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ReflectGet_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Reflect.has".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ReflectHas_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"RegExp".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::RegExp_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"[object RegExp]".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kregexp_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"reject".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kreject_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"relativeTo".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::krelativeTo_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"resizable".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kresizable_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"ResizableArrayBuffer".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ResizableArrayBuffer_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"return".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kreturn_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"revoke".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::krevoke_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"roundingIncrement".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kroundingIncrement_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"roundingMode".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kroundingMode_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"RuntimeError".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::RuntimeError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Script".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Script_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"script".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kscript_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"second".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksecond_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"seconds".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kseconds_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"sentence".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksentence_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"set ".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kset_space_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Set".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Set_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"set".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kset_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Set Iterator".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::SetIterator_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"setPrototypeOf".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksetPrototypeOf_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"ShadowRealm".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ShadowRealm_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"SharedArrayBuffer".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::SharedArrayBuffer_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"short".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kshort_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"sign".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksign_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"size".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksize_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"smallestUnit".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksmallestUnit_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"source".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksource_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"sourceText".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksourceText_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"stack".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kstack_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"stackTraceLimit".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kstackTraceLimit_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"<static_initializer>".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kstatic_initializer_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"sticky".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksticky_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"String".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::String_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"string".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kstring_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"[object String]".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kstring_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"suppressed".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksuppressed_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"SuppressedError".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::SuppressedError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"SuspendError".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::SuspendError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Symbol.iterator".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Symbol_iterator_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Symbol.matchAll".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Symbol_match_all_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Symbol.replace".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Symbol_replace_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"[Symbol.species]".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksymbol_species_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Symbol.species".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Symbol_species_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Symbol.split".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Symbol_split_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Symbol".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Symbol_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"symbol".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ksymbol_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"SyntaxError".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::SyntaxError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"target".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ktarget_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"this".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kthis_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"throw".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kthrow_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"timed-out".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ktimed_out_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"timeZone".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ktimeZone_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"timeZoneId".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ktimeZoneId_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"timeZoneName".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ktimeZoneName_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"toJSON".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ktoJSON_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"toString".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ktoString_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"total".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ktotal_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"true".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::ktrue_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"get TypedArray.prototype.length".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::TypedArrayLength_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"TypeError".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::TypeError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Uint16Array".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Uint16Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Uint32Array".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Uint32Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Uint8Array".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Uint8Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Uint8ClampedArray".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::Uint8ClampedArray_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"undefined".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kundefined_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"[object Undefined]".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kundefined_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"unicode".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kunicode_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"unicodeSets".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kunicodeSets_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"unit".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kunit_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"URIError".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::URIError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"UTC".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::UTC_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"WeakMap".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::WeakMap_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"WeakRef".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::WeakRef_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"WeakSet".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::WeakSet_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"WebAssembly.Exception".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::WebAssemblyException_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"WebAssembly.Module".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::WebAssemblyModule_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"week".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kweek_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"weekOfYear".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kweekOfYear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"weeks".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kweeks_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"with".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kwith_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"word".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kword_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"written".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kwritten_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"year".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kyear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"yearMonthFromFields".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kyearMonthFromFields_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"yearOfWeek".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kyearOfWeek_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, CharTraitsI8> {
            __data: c"years".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        index: RootIndex::kyears_string,
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTypeInit {
    pub type_: InstanceType,
    pub size: i32,
    pub index: RootIndex,
}

pub static STRING_TYPE_TABLE: rt::Const<initializer_list<StringTypeInit>> =
    rt::Const::new(initializer_list::<StringTypeInit> {
        __begin: STRING_TYPE_TABLE_VALUE.p() as *const StringTypeInit,
        __size: 24,
    });

pub static STRING_TYPE_TABLE_VALUE: rt::Const<[StringTypeInit; 24]> = rt::Const::new([
    StringTypeInit {
        type_: instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE,
        size: VARIABLE_SIZE_SENTINEL,
        index: RootIndex::SharedSeqTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE,
        size: VARIABLE_SIZE_SENTINEL,
        index: RootIndex::SharedSeqOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SEQ_TWO_BYTE_STRING_TYPE,
        size: VARIABLE_SIZE_SENTINEL,
        index: RootIndex::SeqTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SEQ_ONE_BYTE_STRING_TYPE,
        size: VARIABLE_SIZE_SENTINEL,
        index: RootIndex::SeqOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE,
        size: VARIABLE_SIZE_SENTINEL,
        index: RootIndex::InternalizedTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE,
        size: VARIABLE_SIZE_SENTINEL,
        index: RootIndex::InternalizedOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE,
        size: size_of::<ExternalTwoByteString>() as i32,
        index: RootIndex::ExternalInternalizedTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE,
        size: size_of::<ExternalOneByteString>() as i32,
        index: RootIndex::ExternalInternalizedOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE,
        size: size_of::<UncachedExternalString>() as i32,
        index: RootIndex::UncachedExternalInternalizedTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE,
        size: size_of::<UncachedExternalString>() as i32,
        index: RootIndex::UncachedExternalInternalizedOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE,
        size: size_of::<UncachedExternalString>() as i32,
        index: RootIndex::UncachedExternalTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE,
        size: size_of::<UncachedExternalString>() as i32,
        index: RootIndex::UncachedExternalOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE,
        size: size_of::<UncachedExternalString>() as i32,
        index: RootIndex::SharedUncachedExternalTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE,
        size: size_of::<UncachedExternalString>() as i32,
        index: RootIndex::SharedUncachedExternalOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE,
        size: size_of::<ExternalTwoByteString>() as i32,
        index: RootIndex::SharedExternalTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE,
        size: size_of::<ExternalOneByteString>() as i32,
        index: RootIndex::SharedExternalOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE,
        size: size_of::<ExternalTwoByteString>() as i32,
        index: RootIndex::ExternalTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE,
        size: size_of::<ExternalOneByteString>() as i32,
        index: RootIndex::ExternalOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::CONS_TWO_BYTE_STRING_TYPE,
        size: size_of::<ConsString>() as i32,
        index: RootIndex::ConsTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::CONS_ONE_BYTE_STRING_TYPE,
        size: size_of::<ConsString>() as i32,
        index: RootIndex::ConsOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SLICED_TWO_BYTE_STRING_TYPE,
        size: size_of::<SlicedString>() as i32,
        index: RootIndex::SlicedTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SLICED_ONE_BYTE_STRING_TYPE,
        size: size_of::<SlicedString>() as i32,
        index: RootIndex::SlicedOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::THIN_TWO_BYTE_STRING_TYPE,
        size: size_of::<ThinString>() as i32,
        index: RootIndex::ThinTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::THIN_ONE_BYTE_STRING_TYPE,
        size: size_of::<ThinString>() as i32,
        index: RootIndex::ThinOneByteStringMap,
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructInit {
    pub type_: InstanceType,
    pub size: i32,
    pub index: RootIndex,
}

#[inline]
pub unsafe fn is_important_struct(type_: InstanceType) -> bool {
    type_ == instance_types::ENUM_CACHE_TYPE || type_ == instance_types::CALL_SITE_INFO_TYPE
}

pub static STRUCT_TABLE: rt::Const<initializer_list<StructInit>> =
    rt::Const::new(initializer_list::<StructInit> { __begin: STRUCT_TABLE_VALUE.p() as *const StructInit, __size: 49 });

pub static STRUCT_TABLE_VALUE: rt::Const<[StructInit; 49]> = rt::Const::new([
    StructInit {
        type_: instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE,
        size: 24,
        index: RootIndex::PromiseFulfillReactionJobTaskMap,
    },
    StructInit {
        type_: instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE,
        size: 24,
        index: RootIndex::PromiseRejectReactionJobTaskMap,
    },
    StructInit { type_: instance_types::ASYNC_RESUME_TASK_TYPE, size: 20, index: RootIndex::AsyncResumeTaskMap },
    StructInit { type_: instance_types::CALLABLE_TASK_TYPE, size: 16, index: RootIndex::CallableTaskMap },
    StructInit { type_: instance_types::CALLBACK_TASK_TYPE, size: 16, index: RootIndex::CallbackTaskMap },
    StructInit {
        type_: instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE,
        size: 24,
        index: RootIndex::PromiseResolveThenableJobTaskMap,
    },
    StructInit { type_: instance_types::ACCESS_CHECK_INFO_TYPE, size: 20, index: RootIndex::AccessCheckInfoMap },
    StructInit { type_: instance_types::ACCESSOR_PAIR_TYPE, size: 12, index: RootIndex::AccessorPairMap },
    StructInit {
        type_: instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE,
        size: 8,
        index: RootIndex::AliasedArgumentsEntryMap,
    },
    StructInit {
        type_: instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE,
        size: 12,
        index: RootIndex::ArrayBoilerplateDescriptionMap,
    },
    StructInit {
        type_: instance_types::ASYNC_GENERATOR_REQUEST_TYPE,
        size: 20,
        index: RootIndex::AsyncGeneratorRequestMap,
    },
    StructInit { type_: instance_types::BREAK_POINT_TYPE, size: 12, index: RootIndex::BreakPointMap },
    StructInit { type_: instance_types::BREAK_POINT_INFO_TYPE, size: 12, index: RootIndex::BreakPointInfoMap },
    StructInit { type_: instance_types::BYTECODE_WRAPPER_TYPE, size: 8, index: RootIndex::BytecodeWrapperMap },
    StructInit { type_: instance_types::CALL_SITE_INFO_TYPE, size: 24, index: RootIndex::CallSiteInfoMap },
    StructInit { type_: instance_types::CLASS_BOILERPLATE_TYPE, size: 32, index: RootIndex::ClassBoilerplateMap },
    StructInit { type_: instance_types::CLASS_POSITIONS_TYPE, size: 12, index: RootIndex::ClassPositionsMap },
    StructInit { type_: instance_types::CODE_WRAPPER_TYPE, size: 8, index: RootIndex::CodeWrapperMap },
    StructInit {
        type_: instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE,
        size: 12,
        index: RootIndex::DebugScriptScopeInfoMap,
    },
    StructInit { type_: instance_types::ENUM_CACHE_TYPE, size: 12, index: RootIndex::EnumCacheMap },
    StructInit { type_: instance_types::ERROR_STACK_DATA_TYPE, size: 12, index: RootIndex::ErrorStackDataMap },
    StructInit {
        type_: instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE,
        size: 20,
        index: RootIndex::ForInEnumeratorHolderMap,
    },
    StructInit {
        type_: instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE,
        size: 40,
        index: RootIndex::FunctionTemplateRareDataMap,
    },
    StructInit { type_: instance_types::MODULE_REQUEST_TYPE, size: 16, index: RootIndex::ModuleRequestMap },
    StructInit { type_: instance_types::PROMISE_CAPABILITY_TYPE, size: 16, index: RootIndex::PromiseCapabilityMap },
    StructInit { type_: instance_types::PROMISE_REACTION_TYPE, size: 24, index: RootIndex::PromiseReactionMap },
    StructInit {
        type_: instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE,
        size: 20,
        index: RootIndex::PropertyDescriptorObjectMap,
    },
    StructInit { type_: instance_types::PROTOTYPE_INFO_TYPE, size: 40, index: RootIndex::PrototypeInfoMap },
    StructInit {
        type_: instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE,
        size: 16,
        index: RootIndex::PrototypeSharedClosureInfoMap,
    },
    StructInit {
        type_: instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE,
        size: 12,
        index: RootIndex::RegExpBoilerplateDescriptionMap,
    },
    StructInit { type_: instance_types::REG_EXP_DATA_WRAPPER_TYPE, size: 8, index: RootIndex::RegExpDataWrapperMap },
    StructInit { type_: instance_types::SCRIPT_TYPE, size: 76, index: RootIndex::ScriptMap },
    StructInit { type_: instance_types::SCRIPT_OR_MODULE_TYPE, size: 12, index: RootIndex::ScriptOrModuleMap },
    StructInit {
        type_: instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE,
        size: 32,
        index: RootIndex::SourceTextModuleInfoEntryMap,
    },
    StructInit { type_: instance_types::STACK_FRAME_INFO_TYPE, size: 20, index: RootIndex::StackFrameInfoMap },
    StructInit { type_: instance_types::STACK_TRACE_INFO_TYPE, size: 12, index: RootIndex::StackTraceInfoMap },
    StructInit {
        type_: instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE,
        size: 12,
        index: RootIndex::TemplateObjectDescriptionMap,
    },
    StructInit { type_: instance_types::TUPLE2_TYPE, size: 12, index: RootIndex::Tuple2Map },
    StructInit { type_: instance_types::WASM_EXCEPTION_TAG_TYPE, size: 8, index: RootIndex::WasmExceptionTagMap },
    StructInit {
        type_: instance_types::ALLOCATION_SITE_TYPE,
        size: size_of::<AllocationSite>() as i32,
        index: RootIndex::AllocationSiteMap,
    },
    StructInit { type_: instance_types::LOAD_HANDLER_TYPE, size: 16, index: RootIndex::LoadHandler1Map },
    StructInit { type_: instance_types::LOAD_HANDLER_TYPE, size: 20, index: RootIndex::LoadHandler2Map },
    StructInit { type_: instance_types::LOAD_HANDLER_TYPE, size: 24, index: RootIndex::LoadHandler3Map },
    StructInit { type_: instance_types::LOAD_HANDLER_TYPE, size: 28, index: RootIndex::LoadHandler4Map },
    StructInit { type_: instance_types::LOAD_HANDLER_TYPE, size: 32, index: RootIndex::LoadHandler5Map },
    StructInit { type_: instance_types::STORE_HANDLER_TYPE, size: 12, index: RootIndex::StoreHandler0Map },
    StructInit { type_: instance_types::STORE_HANDLER_TYPE, size: 16, index: RootIndex::StoreHandler1Map },
    StructInit { type_: instance_types::STORE_HANDLER_TYPE, size: 20, index: RootIndex::StoreHandler2Map },
    StructInit { type_: instance_types::STORE_HANDLER_TYPE, size: 24, index: RootIndex::StoreHandler3Map },
]);

pub static WRITE_STATIC_ROOTS: rt::Global<Option<unsafe fn(*mut Isolate)>> = rt::Global::new(None);

impl SetupIsolateDelegate {
    pub unsafe fn setup_heap_internal(isolate: *mut Isolate) -> bool {
        let heap = Isolate::heap(isolate);
        if !ReadOnlyHeap::roots_init_complete(Isolate::read_only_heap(isolate)) {
            if !Heap::create_read_only_heap_objects(heap) {
                return false;
            }
            if (*WRITE_STATIC_ROOTS.p()).is_some() {
                rt::known(*WRITE_STATIC_ROOTS.p())(isolate);
            }
            Isolate::verify_static_roots(isolate);
            ReadOnlyHeap::on_create_roots_complete(Isolate::read_only_heap(isolate), isolate);
        }
        {
            let object = Heap::read_only_space(heap) as *const ReadOnlySpace;
            ReadOnlySpace::size(object);
        }
        let res = Heap::create_mutable_heap_objects(heap);
        res
    }
}

impl Heap {
    /// Bootstraps the object heap with the core set of objects required to run.
    /// Returns whether it succeeded.
    pub unsafe fn create_read_only_heap_objects(this: *mut Self) -> bool {
        // Create initial maps and important objects.
        if !Self::create_early_read_only_maps_and_objects(this) {
            return false;
        }
        if !Self::create_important_read_only_objects(this) {
            return false;
        }
        // The read only heap is sorted such that often used objects are allocated
        // early for their compressed address to fit into 12bit arm immediates.
        if !Self::create_late_read_only_non_js_receiver_maps(this) {
            return false;
        }
        if !Self::create_read_only_objects(this) {
            return false;
        }
        // Order is important. JSReceiver maps must come after all non-JSReceiver maps
        // in RO space with a sufficiently large gap in address. Currently there are
        // no JSReceiver instances in RO space.
        //
        // See InstanceTypeChecker::kNonJsReceiverMapLimit.
        if !Self::create_late_read_only_js_receiver_maps(this) {
            return false;
        }
        Self::create_read_only_api_objects(this);
        true
    }

    pub unsafe fn create_mutable_heap_objects(this: *mut Self) -> bool {
        let roots = ReadOnlyRoots::from_heap(this);
        // Ensure that all young generation pages are iterable. It must be after heap
        // setup, so that the maps have been created.
        if !Self::new_space(this).is_null() {
            let object = Self::new_space(this);
            ((**(object as *const *const NewSpaceVtable)).make_iterable)(object);
        }
        Self::create_mutable_api_objects(this);
        // Create initial objects
        Self::create_initial_mutable_objects(this);
        Self::create_internal_accessor_info_objects(this);
        let _cmp = cmp_eq_impl(INITIAL_GC_EPOCH, (*this).gc_count);
        rt::check!(_cmp, v8_fatal, c"kInitialGCEpoch == gc_count_");
        Self::set_native_contexts_list(this, TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base));
        Self::set_dirty_js_finalization_registries_list(
            this,
            TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
        );
        Self::set_dirty_js_finalization_registries_list_tail(
            this,
            TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
        );
        true
    }

    // ===========================================================================
    // Allocation methods. =======================================================
    // ===========================================================================

    /// Allocates a JS Map in the heap.
    /// Allocates contextless map in read-only or map (old) space.
    pub unsafe fn allocate_map(
        this: *mut Self,
        allocation_type: AllocationType,
        instance_type: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
    ) -> AllocationResult {
        const { assert!(instance_types::LAST_JS_OBJECT_TYPE as i32 == instance_types::LAST_TYPE as i32) };
        let mut result = TaggedHeapObject::new();
        let allocation = Self::allocate_raw(
            this,
            Map::SIZE,
            allocation_type,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !allocation.to::<TaggedHeapObject, HeapObject>(&raw mut result) {
            return allocation;
        }
        let roots = ReadOnlyRoots::from_heap(this);
        HeapObject::set_map_after_allocation::<Isolate>(
            result.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.meta_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let map = Factory::initialize_map(
            Isolate::factory(Self::isolate(this)),
            cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(result),
            instance_type,
            instance_size,
            elements_kind,
            inobject_properties,
            roots,
            /* during_bootstrap= */ true,
        );
        AllocationResult::from_object(map.base)
    }
}

pub unsafe fn initialize_partial_map(
    isolate: *mut Isolate,
    map: Tagged<Map>,
    meta_map: Tagged<Map>,
    instance_type: InstanceType,
    instance_size: i32,
) {
    HeapObject::set_map_after_allocation::<Isolate>(
        map.arrow() as *mut HeapObject,
        isolate,
        meta_map,
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    Map::set_instance_type(map.arrow(), instance_type);
    Map::set_instance_size(map.arrow(), instance_size);
    Map::set_visitor_id(map.arrow(), Map::get_visitor_id(map));
    Map::set_inobject_properties_start_or_constructor_function_index(map.arrow(), 0);
    Map::set_prototype_validity_cell(
        map.arrow(),
        TaggedSmiUnionCell::from_tagged_smi(Map::NO_VALIDITY_CELL_SENTINEL),
        RELAXED_STORE,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    Map::set_in_object_unused_property_fields(map.arrow(), 0);
    Map::set_bit_field(map.arrow(), MapBits1::new(0));
    Map::set_bit_field2(map.arrow(), MapBits2::from_u8(0));
    let bit_field3 =
        (BitFieldI32_0_10::encode_i32::<{ BitFieldI32_0_10::MAX }, { BIT_FIELD_SHIFT_0 }>(INVALID_ENUM_CACHE_SENTINEL)
            | BitFieldBool22::encode_bool::<{ BIT_FIELD_SHIFT_22 }>(true)
            | BitFieldI32_29::encode_i32::<{ BitFieldI32_29::MAX }, { BIT_FIELD_SHIFT_29 }>(Map::NO_SLACK_TRACKING))
            as i32;
    Map::set_bit_field3(map.arrow(), MapBits3::from_u32(bit_field3 as u32));
    Map::set_elements_kind(map.arrow(), ElementsKind::TERMINAL_FAST_ELEMENTS_KIND);
}

impl Heap {
    /// Allocates a partial map for bootstrapping.
    pub unsafe fn allocate_partial_map(
        this: *mut Self,
        instance_type: InstanceType,
        instance_size: i32,
    ) -> AllocationResult {
        let mut result = TaggedObject::new();
        let allocation = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !allocation.to::<TaggedObject, Object>(&raw mut result) {
            return allocation;
        }
        // Cast<Map> cannot be used due to uninitialized map field.
        let map = unchecked_cast::<Tagged<Map>>(result);
        initialize_partial_map(
            Self::isolate(this),
            map,
            unchecked_cast::<Tagged<Map>>(Isolate::root(Self::isolate(this), RootIndex::MetaMap)),
            instance_type,
            instance_size,
        );
        AllocationResult::from_object(map.base)
    }

    pub unsafe fn finalize_partial_map(this: *mut Self, map: Tagged<Map>) {
        let roots = ReadOnlyRoots::from_heap(this);
        Map::set_dependent_code(
            map.arrow(),
            DependentCode::empty_dependent_code(&raw const roots),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_raw_transitions(
            map.arrow(),
            TaggedSmiUnionMapTransitionArray::from_tagged_smi(Smi::zero()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_instance_descriptors_i32(
            map.arrow(),
            <Tagged<DescriptorArray>>::from_tagged_read_only(roots.empty_descriptor_array()),
            0,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Map::init_prototype_and_constructor_or_back_pointer_during_bootstrap(map.arrow(), roots);
    }

    /// Allocates a heap object based on the map.
    pub unsafe fn allocate(
        this: *mut Self,
        map: DirectHandle<Map>,
        allocation_type: AllocationType,
    ) -> AllocationResult {
        let size = Map::instance_size(map.arrow().arrow().arrow());
        let mut result = TaggedHeapObject::new();
        let allocation = Self::allocate_raw(
            this,
            size,
            allocation_type,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !allocation.to::<TaggedHeapObject, HeapObject>(&raw mut result) {
            return allocation;
        }
        // New space objects are allocated white.
        let write_barrier_mode: WriteBarrierMode = if matches!(allocation_type, AllocationType::Young) {
            WriteBarrierMode::SKIP_WRITE_BARRIER
        } else {
            WriteBarrierMode::UPDATE_WRITE_BARRIER
        };
        HeapObject::set_map_after_allocation::<Isolate>(
            result.arrow(),
            Self::isolate(this),
            map.deref(),
            write_barrier_mode,
        );
        AllocationResult::from_object(result)
    }

    pub unsafe fn create_early_read_only_maps_and_objects(this: *mut Self) -> bool {
        // Setup maps and objects which are used often, or used in
        // create_important_read_only_objects.
        let roots = ReadOnlyRoots::from_heap(this);
        // First create the following, in the following order:
        //   - Undefined value
        //   - Null value
        //   - Empty string
        //   - False value
        //   - True value
        //   - /String maps
        //     \...
        //   - Symbol map
        //   - Meta-map
        //   - Undefined map
        //   - Null map
        //   - Boolean map
        //
        // This is so that:
        //   1. The falsy values are the first in the space, allowing ToBoolean false
        //      checks to be a single less-than.
        //   2. The true value is immediately after the falsy values, so that we can
        //      use a single compare's condition flags to check both falsy and true.
        //   3. The string maps are all together, and are the first maps, allowing
        //      them to be checked with a single less-than if we know we have a map.
        //   4. The symbol map is with the string maps, for similarly fast Name
        //      checks.

        let mut obj = TaggedHeapObject::new();
        // We're a bit loose with raw pointers here for readability -- this is all
        // guaranteed to be safe anyway since the allocations can't cause a GC, so
        // disable gcmole in this range.
        let alloc_ = Self::allocate_raw(
            this,
            size_of::<Undefined>() as i32,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let undefined_value = unchecked_cast_heap_object::<Tagged<Undefined>>(obj);
        Self::set_undefined_value(this, undefined_value);
        let alloc_ = Self::allocate_raw(
            this,
            size_of::<Null>() as i32,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let null_value = unchecked_cast_heap_object::<Tagged<Null>>(obj);
        Self::set_null_value(this, null_value);
        let alloc_ = Self::allocate_raw(
            this,
            SeqOneByteString::size_for(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let empty_string = unchecked_cast_heap_object::<Tagged<InternalizedString>>(obj);
        Self::set_empty_string(this, empty_string);
        let alloc_ = Self::allocate_raw(
            this,
            size_of::<False>() as i32,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let false_value = unchecked_cast_heap_object::<Tagged<False>>(obj);
        Self::set_false_value(this, false_value);
        let alloc_ = Self::allocate_raw(
            this,
            size_of::<True>() as i32,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let true_value = unchecked_cast_heap_object::<Tagged<True>>(obj);
        Self::set_true_value(this, true_value);
        for entry in rt::each((*STRING_TYPE_TABLE.p()).begin(), (*STRING_TYPE_TABLE.p()).end()) {
            let alloc_ = Self::allocate_raw(
                this,
                Map::SIZE,
                AllocationType::ReadOnly,
                AllocationOrigin::Runtime,
                AllocationAlignment::TaggedAligned,
            );
            if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
                return false;
            }
            let mut map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
            *RootsTable::index_mut(Self::roots_table(this), (*entry).index) = map.base.base.ptr();
        }
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let symbol_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_symbol_map(this, symbol_map);
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let meta_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_meta_map(this, meta_map);
        // Keep HeapNumber and Oddball maps together for cheap number_or_oddball
        // checks.
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let undefined_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_undefined_map(this, undefined_map);
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let null_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_null_map(this, null_map);
        // Keep HeapNumber and Boolean maps together for cheap NumberOrBoolean
        // checks.
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let boolean_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_boolean_map(this, boolean_map);
        // Keep HeapNumber and BigInt maps together for cheaper numerics checks.
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let heap_number_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_heap_number_map(this, heap_number_map);
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let bigint_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_bigint_map(this, bigint_map);
        // Keep FreeSpace and filler maps together for cheap
        // `is_free_space_or_filler()`.
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let free_space_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_free_space_map(this, free_space_map);
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let one_pointer_filler_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_one_pointer_filler_map(this, one_pointer_filler_map);
        let alloc_ = Self::allocate_raw(
            this,
            Map::SIZE,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let two_pointer_filler_map = unchecked_cast_heap_object::<Tagged<Map>>(obj);
        Self::set_two_pointer_filler_map(this, two_pointer_filler_map);
        // Then, initialise the initial maps.
        initialize_partial_map(
            Self::isolate(this),
            meta_map,
            meta_map,
            instance_types::MAP_TYPE,
            VARIABLE_SIZE_SENTINEL,
        );
        initialize_partial_map(
            Self::isolate(this),
            undefined_map,
            meta_map,
            instance_types::ODDBALL_TYPE,
            size_of::<Undefined>() as i32,
        );
        initialize_partial_map(
            Self::isolate(this),
            null_map,
            meta_map,
            instance_types::ODDBALL_TYPE,
            size_of::<Null>() as i32,
        );
        initialize_partial_map(
            Self::isolate(this),
            boolean_map,
            meta_map,
            instance_types::ODDBALL_TYPE,
            size_of::<Boolean>() as i32,
        );
        Map::set_constructor_function_index(boolean_map.arrow(), ContextField::BOOLEAN_FUNCTION_INDEX as i32);
        initialize_partial_map(
            Self::isolate(this),
            heap_number_map,
            meta_map,
            instance_types::HEAP_NUMBER_TYPE,
            size_of::<HeapNumber>() as i32,
        );
        Map::set_constructor_function_index(heap_number_map.arrow(), ContextField::NUMBER_FUNCTION_INDEX as i32);
        initialize_partial_map(
            Self::isolate(this),
            bigint_map,
            meta_map,
            instance_types::BIGINT_TYPE,
            VARIABLE_SIZE_SENTINEL,
        );
        initialize_partial_map(
            Self::isolate(this),
            free_space_map,
            meta_map,
            instance_types::FREE_SPACE_TYPE,
            VARIABLE_SIZE_SENTINEL,
        );
        initialize_partial_map(
            Self::isolate(this),
            one_pointer_filler_map,
            meta_map,
            instance_types::FILLER_TYPE,
            TAGGED_SIZE,
        );
        initialize_partial_map(
            Self::isolate(this),
            two_pointer_filler_map,
            meta_map,
            instance_types::FILLER_TYPE,
            2 * TAGGED_SIZE,
        );
        for entry in rt::each((*STRING_TYPE_TABLE.p()).begin(), (*STRING_TYPE_TABLE.p()).end()) {
            let mut map = unchecked_cast::<Tagged<Map>>(roots.object_at((*entry).index));
            initialize_partial_map(Self::isolate(this), map, meta_map, (*entry).type_, (*entry).size);
            Map::set_constructor_function_index(map.arrow(), ContextField::STRING_FUNCTION_INDEX as i32);
            // Strings change maps in-place (e.g., when internalizing them). Thus they
            // are marked unstable to let the compilers not depend on them not
            // changing.
            Map::mark_unstable(map.arrow());
        }
        initialize_partial_map(
            Self::isolate(this),
            symbol_map,
            meta_map,
            instance_types::SYMBOL_TYPE,
            size_of::<Symbol>() as i32,
        );
        Map::set_constructor_function_index(symbol_map.arrow(), ContextField::SYMBOL_FUNCTION_INDEX as i32);
        // Finally, initialise the non-map objects using those maps.
        let witness = AllocationWitness::new(undefined_value.base, roots, AllocationType::ReadOnly);
        Undefined::construct(
            HeapObject::operator_new(size_of::<Undefined>(), &raw const witness) as *mut Undefined,
            &raw const witness,
        );
        let witness = AllocationWitness::new(null_value.base, roots, AllocationType::ReadOnly);
        Null::construct(
            HeapObject::operator_new(size_of::<Null>(), &raw const witness) as *mut Null,
            &raw const witness,
        );
        let witness = AllocationWitness::new(true_value.base, roots, AllocationType::ReadOnly);
        True::construct(
            HeapObject::operator_new(size_of::<True>(), &raw const witness) as *mut True,
            &raw const witness,
        );
        let witness = AllocationWitness::new(false_value.base, roots, AllocationType::ReadOnly);
        False::construct(
            HeapObject::operator_new(size_of::<False>(), &raw const witness) as *mut False,
            &raw const witness,
        );
        // The empty string is initialised with an empty hash despite being
        // internalized -- this will be calculated once the hashseed is available.
        // TODO(leszeks): Unify this initialisation with normal string
        // initialisation.
        HeapObject::set_map_after_allocation::<Isolate>(
            empty_string.arrow() as *mut HeapObject,
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.unchecked_internalized_one_byte_string_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        SeqOneByteString::clear_padding_destructively(
            cast::<Tagged<InternalizedString>, Tagged<SeqOneByteString>, SeqOneByteString, InternalizedString>(
                empty_string,
            )
            .arrow(),
            0,
        );
        String::set_length(empty_string.arrow() as *mut String, 0);
        Name::set_raw_hash_field(empty_string.arrow() as *mut Name, Name::EMPTY_HASH_FIELD as u32);
        // Partial map allocation
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::FIXED_ARRAY_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_fixed_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::TRUSTED_FIXED_ARRAY_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_trusted_fixed_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::PROTECTED_FIXED_ARRAY_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_protected_fixed_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::WEAK_FIXED_ARRAY_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_weak_fixed_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_weak_homomorphic_fixed_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_trusted_weak_fixed_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_protected_weak_fixed_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::WEAK_ARRAY_LIST_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_weak_array_list_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::FIXED_ARRAY_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_fixed_cow_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::DESCRIPTOR_ARRAY_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_descriptor_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_partial_map(this, instance_types::HOLE_TYPE, VARIABLE_SIZE_SENTINEL)
            .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_hole_map(this, map);
        // Some struct maps which we need for later dependencies
        for entry in rt::each((*STRUCT_TABLE.p()).begin(), (*STRUCT_TABLE.p()).end()) {
            if !is_important_struct((*entry).type_) {
                continue;
            }
            let mut map = <Tagged<Map>>::new();
            if !Self::allocate_partial_map(this, (*entry).type_, (*entry).size).to::<Tagged<Map>, Map>(&raw mut map) {
                return false;
            }
            *RootsTable::index_mut(Self::roots_table(this), (*entry).index) = map.base.base.ptr();
        }
        let alloc_ = Self::allocate_raw(
            this,
            <TaggedArrayBase<FixedArray, Object>>::size_for(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.fixed_array_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(
            cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(obj).arrow() as *mut FixedArrayBase,
            0,
        );
        Self::set_empty_fixed_array(this, cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(obj));
        let alloc_ = Self::allocate_raw(
            this,
            <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::size_for(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.weak_fixed_array_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(
            cast::<TaggedHeapObject, Tagged<WeakFixedArray>, WeakFixedArray, HeapObject>(obj).arrow()
                as *mut FixedArrayBase,
            0,
        );
        Self::set_empty_weak_fixed_array(
            this,
            cast::<TaggedHeapObject, Tagged<WeakFixedArray>, WeakFixedArray, HeapObject>(obj),
        );
        let allocation = Self::allocate_raw(
            this,
            WeakArrayList::size_for_capacity(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !allocation.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.weak_array_list_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        TaggedArrayBaseWeakArrayList::set_capacity(
            cast::<TaggedHeapObject, Tagged<WeakArrayList>, WeakArrayList, HeapObject>(obj).arrow()
                as *mut TaggedArrayBaseWeakArrayList,
            0,
        );
        WeakArrayList::set_length(
            cast::<TaggedHeapObject, Tagged<WeakArrayList>, WeakArrayList, HeapObject>(obj).arrow(),
            0,
        );
        Self::set_empty_weak_array_list(
            this,
            cast::<TaggedHeapObject, Tagged<WeakArrayList>, WeakArrayList, HeapObject>(obj),
        );
        // Allocate the empty enum cache.
        if !Self::allocate_raw(
            this,
            size_of::<EnumCache>() as i32,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        )
        .to::<TaggedHeapObject, HeapObject>(&raw mut obj)
        {
            return false;
        }
        let witness = AllocationWitness::new(obj, roots, AllocationType::ReadOnly);
        let p = HeapObject::operator_new(size_of::<EnumCache>(), &raw const witness) as *mut EnumCache;
        EnumCache::construct(
            p,
            &raw const witness,
            <Tagged<FixedArray>>::from_tagged_read_only(roots.empty_fixed_array()),
            <Tagged<FixedArray>>::from_tagged_read_only(roots.empty_fixed_array()),
        );
        Self::set_empty_enum_cache(this, <Tagged<EnumCache>>::from_ptr(p));
        // Allocate the empty descriptor array.
        let size = DescriptorArray::size_for(0);
        if !Self::allocate_raw(
            this,
            size,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        )
        .to::<TaggedHeapObject, HeapObject>(&raw mut obj)
        {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.descriptor_array_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let array = cast::<TaggedHeapObject, Tagged<DescriptorArray>, DescriptorArray, HeapObject>(obj);
        DescriptorArray::initialize(
            array.arrow(),
            <Tagged<EnumCache>>::from_tagged_read_only(roots.empty_enum_cache()),
            roots.undefined_value().base.base,
            0,
            0,
        );
        DescriptorArray::set_fast_iterable(array.arrow(), FastIterableState::JsonFast);
        Self::set_empty_descriptor_array(
            this,
            cast::<TaggedHeapObject, Tagged<DescriptorArray>, DescriptorArray, HeapObject>(obj),
        );
        // Fix the instance_descriptors for the existing maps.
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.meta_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.fixed_array_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.trusted_fixed_array_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.protected_fixed_array_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.weak_fixed_array_map()));
        Self::finalize_partial_map(
            this,
            <Tagged<Map>>::from_tagged_read_only(roots.weak_homomorphic_fixed_array_map()),
        );
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.weak_array_list_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.trusted_weak_fixed_array_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.protected_weak_fixed_array_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.fixed_cow_array_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.descriptor_array_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.undefined_map()));
        Map::set_is_undetectable(roots.undefined_map().base.arrow(), true);
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.null_map()));
        Map::set_is_undetectable(roots.null_map().base.arrow(), true);
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.boolean_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.heap_number_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.bigint_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.hole_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.symbol_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.free_space_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.one_pointer_filler_map()));
        Self::finalize_partial_map(this, <Tagged<Map>>::from_tagged_read_only(roots.two_pointer_filler_map()));
        for entry in rt::each((*STRUCT_TABLE.p()).begin(), (*STRUCT_TABLE.p()).end()) {
            if !is_important_struct((*entry).type_) {
                continue;
            }
            Self::finalize_partial_map(
                this,
                cast::<TaggedObject, Tagged<Map>, Map, Object>(roots.object_at((*entry).index)),
            );
        }
        for entry in rt::each((*STRING_TYPE_TABLE.p()).begin(), (*STRING_TYPE_TABLE.p()).end()) {
            Self::finalize_partial_map(
                this,
                cast::<TaggedObject, Tagged<Map>, Map, Object>(roots.object_at((*entry).index)),
            );
        }
        // Map allocation
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SCOPE_INFO_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_scope_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::FIXED_ARRAY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_module_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_closure_feedback_cell_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::FEEDBACK_VECTOR_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_feedback_vector_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::FOREIGN_TYPE,
            size_of::<Foreign>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_foreign_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TRUSTED_FOREIGN_TYPE,
            size_of::<TrustedForeign>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_trusted_foreign_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::HASH_SEED_WRAPPER_TYPE,
            size_of::<HashSeedWrapper>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_hash_seed_wrapper_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::MEGA_DOM_HANDLER_TYPE,
            size_of::<MegaDomHandler>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_mega_dom_handler_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::FIXED_DOUBLE_ARRAY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_fixed_double_array_map(this, map);
        Map::set_elements_kind(roots.fixed_double_array_map().base.arrow(), ElementsKind::HOLEY_DOUBLE_ELEMENTS);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::FEEDBACK_METADATA_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_feedback_metadata_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::BYTE_ARRAY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_byte_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TRUSTED_BYTE_ARRAY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_trusted_byte_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::BYTECODE_ARRAY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_bytecode_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::PROPERTY_ARRAY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_property_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SMALL_ORDERED_HASH_MAP_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_small_ordered_hash_map_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SMALL_ORDERED_HASH_SET_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_small_ordered_hash_set_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_small_ordered_name_dictionary_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::INSTRUCTION_STREAM_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_instruction_stream_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::CELL_TYPE,
            size_of::<Cell>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_cell_map(this, map);
        // The invalid_prototype_validity_cell is needed for JSObject maps.
        let alloc_ = Self::allocate_raw(
            this,
            size_of::<Cell>() as i32,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let witness = AllocationWitness::new(obj, roots, AllocationType::ReadOnly);
        let p_2 = HeapObject::operator_new(size_of::<Cell>(), &raw const witness) as *mut Cell;
        Cell::construct_with_value_cleared_weak_value(p_2, &raw const witness, Map::PROTOTYPE_CHAIN_INVALID);
        Self::set_invalid_prototype_validity_cell(this, <Tagged<Cell>>::from_ptr(p_2));
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::PROPERTY_CELL_TYPE,
            size_of::<PropertyCell>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_global_property_cell_map(this, map);
        // Allocated early so that its address fits an arm64 compare immediate;
        // optimized code compares context slots against it.
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::CONTEXT_CELL_TYPE,
            size_of::<ContextCell>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_context_cell_map(this, map);
        // The "no closures" and "one closure" FeedbackCell maps need
        // to be marked unstable because their objects can change maps.
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::FEEDBACK_CELL_TYPE,
            size_of::<FeedbackCell>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_no_closures_cell_map(this, map);
        Map::mark_unstable(roots.no_closures_cell_map().base.arrow());
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::FEEDBACK_CELL_TYPE,
            size_of::<FeedbackCell>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_one_closure_cell_map(this, map);
        Map::mark_unstable(roots.one_closure_cell_map().base.arrow());
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::FEEDBACK_CELL_TYPE,
            size_of::<FeedbackCell>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_many_closures_cell_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TRANSITION_ARRAY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_transition_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::HASH_TABLE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_hash_table_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::ORDERED_NAME_DICTIONARY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_ordered_name_dictionary_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::NAME_DICTIONARY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_name_dictionary_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SWISS_NAME_DICTIONARY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_swiss_name_dictionary_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::GLOBAL_DICTIONARY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_global_dictionary_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::NUMBER_DICTIONARY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_number_dictionary_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::REGISTERED_SYMBOL_TABLE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_registered_symbol_table_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::ARRAY_LIST_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_array_list_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::ACCESSOR_INFO_TYPE,
            AccessorInfo::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_accessor_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::INTERCEPTOR_INFO_TYPE,
            InterceptorInfo::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_interceptor_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::PREPARSE_DATA_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_preparse_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SHARED_FUNCTION_INFO_TYPE,
            SharedFunctionInfo::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_shared_function_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::CODE_TYPE,
            Code::SIZE as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_code_map(this, map);
        true
    }

    pub unsafe fn create_late_read_only_non_js_receiver_maps(this: *mut Self) -> bool {
        // Setup the struct maps.
        for entry in rt::each((*STRUCT_TABLE.p()).begin(), (*STRUCT_TABLE.p()).end()) {
            if is_important_struct((*entry).type_) {
                continue;
            }
            let mut map = <Tagged<Map>>::new();
            if !Self::allocate_map(
                this,
                AllocationType::ReadOnly,
                (*entry).type_,
                (*entry).size,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
            )
            .to::<Tagged<Map>, Map>(&raw mut map)
            {
                return false;
            }
            *RootsTable::index_mut(Self::roots_table(this), (*entry).index) = map.base.base.ptr();
        }
        // The DescriptorArray map is pre-allocated and initialized above.
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE,
            size_of::<HeapNumber>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_uninitialized_heap_number_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turboshaft_word32set_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turboshaft_word64set_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turboshaft_float64set_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE,
            OnHeapBasicBlockProfilerData::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_on_heap_basic_block_profiler_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOFAN_BITSET_TYPE_TYPE,
            TurbofanBitsetType::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turbofan_bitset_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOFAN_UNION_TYPE_TYPE,
            TurbofanUnionType::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turbofan_union_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOFAN_RANGE_TYPE_TYPE,
            TurbofanRangeType::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turbofan_range_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE,
            TurbofanHeapConstantType::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turbofan_heap_constant_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE,
            TurbofanOtherNumberConstantType::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turbofan_other_number_constant_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE,
            TurboshaftWord32RangeType::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turboshaft_word32range_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE,
            TurboshaftWord64RangeType::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turboshaft_word64range_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE,
            TurboshaftFloat64RangeType::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turboshaft_float64range_type_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SORT_STATE_TYPE,
            SortState::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_sort_state_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_FAST_API_CALL_DATA_TYPE,
            WasmFastApiCallData::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_fast_api_call_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_STRING_VIEW_ITER_TYPE,
            WasmStringViewIter::size_for(),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_string_view_iter_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::ORDERED_HASH_MAP_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_ordered_hash_map_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::ORDERED_HASH_SET_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_ordered_hash_set_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_simple_number_dictionary_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SIMPLE_NAME_DICTIONARY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_simple_name_dictionary_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_name_to_index_hash_table_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::DOUBLE_STRING_CACHE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_double_string_cache_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::EMBEDDER_DATA_ARRAY_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_embedder_data_array_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::EPHEMERON_HASH_TABLE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_ephemeron_hash_table_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SCRIPT_CONTEXT_TABLE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_script_context_table_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_sloppy_arguments_elements_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_object_boilerplate_description_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::COVERAGE_INFO_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_coverage_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::REG_EXP_MATCH_INFO_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_regexp_match_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::REG_EXP_DATA_TYPE,
            size_of::<RegExpData>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_regexp_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::ATOM_REG_EXP_DATA_TYPE,
            size_of::<AtomRegExpData>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_atom_regexp_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::IR_REG_EXP_DATA_TYPE,
            size_of::<IrRegExpData>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_ir_regexp_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SOURCE_TEXT_MODULE_TYPE,
            size_of::<SourceTextModule>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_source_text_module_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SYNTHETIC_MODULE_TYPE,
            size_of::<SyntheticModule>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_synthetic_module_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_IMPORT_DATA_TYPE,
            WasmImportData::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_import_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_CAPI_FUNCTION_DATA_TYPE,
            WasmCapiFunctionData::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_capi_function_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE,
            WasmExportedFunctionData::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_exported_function_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_INTERNAL_FUNCTION_TYPE,
            WasmInternalFunction::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_internal_function_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_FUNC_REF_TYPE,
            WasmFuncRef::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_func_ref_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_RESUME_DATA_TYPE,
            WasmResumeData::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_resume_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_SUSPENDER_OBJECT_TYPE,
            WasmSuspenderObject::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_suspender_object_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_CONTINUATION_OBJECT_TYPE,
            WasmContinuationObject::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_continuation_object_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_STACK_OBJECT_TYPE,
            WasmStackObject::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_stack_object_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_TYPE_INFO_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_type_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_NULL_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_null_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE,
            WasmTrustedInstanceData::SIZE as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_trusted_instance_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_DISPATCH_TABLE_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_dispatch_table_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_dispatch_table_for_imports_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::WEAK_CELL_TYPE,
            size_of::<WeakCell>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_weak_cell_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::DICTIONARY_TEMPLATE_INFO_TYPE,
            size_of::<DictionaryTemplateInfo>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_dictionary_template_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::FUNCTION_TEMPLATE_INFO_TYPE,
            size_of::<FunctionTemplateInfo>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_function_template_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::OBJECT_TEMPLATE_INFO_TYPE,
            size_of::<ObjectTemplateInfo>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_object_template_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::INTERPRETER_DATA_TYPE,
            size_of::<InterpreterData>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_interpreter_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::DEBUG_INFO_TYPE,
            size_of::<DebugInfo>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_debug_info_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE,
            size_of::<UncompiledDataWithoutPreparseData>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_uncompiled_data_without_preparse_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE,
            size_of::<UncompiledDataWithPreparseData>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_uncompiled_data_with_preparse_data_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE,
            size_of::<UncompiledDataWithoutPreparseDataWithJob>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_uncompiled_data_without_preparse_data_with_job_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE,
            size_of::<UncompiledDataWithPreparseDataAndJob>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_uncompiled_data_with_preparse_data_and_job_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE,
            SharedFunctionInfoWrapper::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_shared_function_info_wrapper_map(this, map);
        true
    }

    pub unsafe fn create_late_read_only_js_receiver_maps(this: *mut Self) -> bool {
        let _late_jsreceiver_maps_handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let roots = ReadOnlyRoots::from_heap(this);
        // JSMessageObject and JSExternalObject types are wrappers around a set
        // of primitive values and exist only for the purpose of passing the data
        // across V8 Api. They are not supposed to be leaked to user JS code
        // except from d8 tests and they are not proper JSReceivers.
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::JS_MESSAGE_OBJECT_TYPE,
            size_of::<JSMessageObject>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_message_object_map(this, map);
        Map::set_enum_length(roots.message_object_map().base.arrow(), 0);
        Map::set_is_extensible(roots.message_object_map().base.arrow(), false);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::JS_EXTERNAL_OBJECT_TYPE,
            size_of::<JSExternalObject>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_external_map(this, map);
        Map::set_enum_length(roots.external_map().base.arrow(), 0);
        Map::set_is_extensible(roots.external_map().base.arrow(), false);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE,
            CppHeapExternalObject::HEADER_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_cpp_heap_external_map(this, map);
        let mut map = <Tagged<Map>>::new();
        if !Self::allocate_map(
            this,
            AllocationType::ReadOnly,
            instance_types::CPP_GCMANAGED_BASE_TYPE,
            CppGCManagedBase::HEADER_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .to::<Tagged<Map>, Map>(&raw mut map)
        {
            return false;
        }
        Self::set_cpp_gc_managed_base_map(this, map);
        true
    }

    /// For static-roots builds, pads the object to the required size.
    /// For static roots we need the r/o space to have identical layout on all
    /// compile targets. Varying objects are padded to their biggest size.
    pub unsafe fn static_roots_ensure_allocated_size(this: *mut Self, obj: DirectHandle<HeapObject>, required: i32) {
        let obj_size = HeapObject::size(obj.arrow().arrow_heap_object().arrow());
        if required == obj_size {
            return;
        }
        check_lt!(obj_size, required, c"obj_size < required");
        let filler_size = required.wrapping_sub(obj_size);
        let filler = HeapAllocator::allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            Self::allocator(this),
            filler_size,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        Self::create_filler_object_at(
            this,
            filler.address(),
            filler_size,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(true),
            optional::<AllocationType>::new_allocation_type(),
        );
        check_eq_3!(
            filler.address(),
            HeapObject::address(obj.arrow().arrow_heap_object().arrow()).wrapping_add(obj_size as usize),
            c"filler.address() == obj->address() + obj_size"
        );
        check_eq_3!(
            filler.address().wrapping_add(HeapObject::size(filler.arrow()) as usize),
            HeapObject::address(obj.arrow().arrow_heap_object().arrow()).wrapping_add(required as usize),
            c"filler.address() + filler->Size() == obj->address() + required"
        );
    }

    pub unsafe fn create_important_read_only_objects(this: *mut Self) -> bool {
        // Allocate some objects early to get addresses to fit as arm64 immediates.
        let mut obj = TaggedHeapObject::new();
        let roots = ReadOnlyRoots::from_isolate(Self::isolate(this));
        let _initial_objects_handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        // Hash seed for strings

        let factory = Isolate::factory(Self::isolate(this));
        Self::set_hash_seed(this, Factory::new_hash_seed_wrapper(factory).deref());
        HashSeed::initialize_roots(Self::isolate(this));
        // Important strings and symbols
        for entry in
            rt::each((*IMPORTANT_CONSTANT_STRING_TABLE.p()).begin(), (*IMPORTANT_CONSTANT_STRING_TABLE.p()).end())
        {
            if matches!((*entry).index, RootIndex::kempty_string) {
                // Special case the empty string, since it's allocated and initialised in
                // the initial section.
                StringTable::insert_empty_string_for_bootstrapping(
                    Isolate::string_table(Self::isolate(this)),
                    Self::isolate(this),
                );
            } else {
                let str_ = DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::internalize_string_u8::<Isolate>(
                        factory as *mut FactoryBase<Factory>,
                        one_byte_vector_with_length((*entry).contents.data(), (*entry).contents.size()),
                    ),
                );
                *RootsTable::index_mut(Self::roots_table(this), (*entry).index) =
                    HeapObject::ptr(str_.arrow().arrow().arrow() as *const HeapObject);
            }
        }
        // not used
        let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
            Isolate::factory(Self::isolate(this)),
            AllocationType::ReadOnly,
        ));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::knot_mapped_symbol) =
            HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
        let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
            Isolate::factory(Self::isolate(this)),
            AllocationType::ReadOnly,
        ));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::kuninitialized_symbol) =
            HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
        let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
            Isolate::factory(Self::isolate(this)),
            AllocationType::ReadOnly,
        ));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::kmegamorphic_symbol) =
            HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
        let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
            Isolate::factory(Self::isolate(this)),
            AllocationType::ReadOnly,
        ));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::kelements_transition_symbol) =
            HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
        let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
            Isolate::factory(Self::isolate(this)),
            AllocationType::ReadOnly,
        ));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::kmega_dom_symbol) =
            HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
        // SYMBOL_INIT used again later.
        // Empty elements
        let empty_property_dictionary = DirectHandle::<NameDictionary>::from_handle(NameDictionary::make::<Isolate>(
            Self::isolate(this),
            1,
            AllocationType::ReadOnly,
            MinimumCapacity::USE_CUSTOM_MINIMUM_CAPACITY,
        ));
        Self::set_empty_property_dictionary(this, empty_property_dictionary.deref());
        // Allocate the empty OrderedNameDictionary
        let empty_ordered_property_dictionary = DirectHandle::<OrderedNameDictionary>::from_handle(
            OrderedNameDictionary::allocate_empty(Self::isolate(this), AllocationType::ReadOnly).to_handle_checked(),
        );
        Self::set_empty_ordered_property_dictionary(this, empty_ordered_property_dictionary.deref());
        if !Self::allocate_raw(
            this,
            <PrimitiveArrayBase<ByteArray, u8>>::size_for(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        )
        .to::<TaggedHeapObject, HeapObject>(&raw mut obj)
        {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.byte_array_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(
            cast::<TaggedHeapObject, Tagged<ByteArray>, ByteArray, HeapObject>(obj).arrow() as *mut FixedArrayBase,
            0,
        );
        Self::set_empty_byte_array(this, cast::<TaggedHeapObject, Tagged<ByteArray>, ByteArray, HeapObject>(obj));
        let alloc_ = Self::allocate_raw(
            this,
            ScopeInfo::size_for(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.scope_info_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let flags: i32 = 0;
        ScopeInfo::set_flags(
            cast::<TaggedHeapObject, Tagged<ScopeInfo>, ScopeInfo, HeapObject>(obj).arrow(),
            ScopeInfoFlags::from_u32(flags as u32),
            RELAXED_STORE,
        );
        ScopeInfo::set_context_local_count(
            cast::<TaggedHeapObject, Tagged<ScopeInfo>, ScopeInfo, HeapObject>(obj).arrow(),
            0,
        );
        ScopeInfo::set_parameter_count(
            cast::<TaggedHeapObject, Tagged<ScopeInfo>, ScopeInfo, HeapObject>(obj).arrow(),
            0,
        );
        ScopeInfo::set_position_info_start(
            cast::<TaggedHeapObject, Tagged<ScopeInfo>, ScopeInfo, HeapObject>(obj).arrow(),
            0,
        );
        ScopeInfo::set_position_info_end(
            cast::<TaggedHeapObject, Tagged<ScopeInfo>, ScopeInfo, HeapObject>(obj).arrow(),
            0,
        );
        Self::set_empty_scope_info(this, cast::<TaggedHeapObject, Tagged<ScopeInfo>, ScopeInfo, HeapObject>(obj));
        if !Self::allocate_raw(
            this,
            <TaggedArrayBase<FixedArray, Object>>::size_for(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        )
        .to::<TaggedHeapObject, HeapObject>(&raw mut obj)
        {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.property_array_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        PropertyArray::initialize_length(
            cast::<TaggedHeapObject, Tagged<PropertyArray>, PropertyArray, HeapObject>(obj).arrow(),
            0,
        );
        Self::set_empty_property_array(
            this,
            cast::<TaggedHeapObject, Tagged<PropertyArray>, PropertyArray, HeapObject>(obj),
        );
        // Compared against by optimized code, like the context cell map.
        Self::set_undefined_context_cell(
            this,
            Factory::new_context_cell(
                factory,
                DirectHandle::<UnionHeapNumberBigInt>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                    factory as *mut FactoryBase<Factory>,
                )),
                AllocationType::ReadOnly,
            )
            .deref(),
        );
        // Heap Numbers
        // The -0 value must be set before NewNumber works.
        Self::set_minus_zero_value(
            this,
            FactoryBase::<Factory>::new_heap_number_read_only(factory as *mut FactoryBase<Factory>, -0.0).deref(),
        );
        Self::set_nan_value(
            this,
            FactoryBase::<Factory>::new_heap_number_read_only(factory as *mut FactoryBase<Factory>, f64::NAN).deref(),
        );
        Self::set_undefined_nan_value(
            this,
            FactoryBase::<Factory>::new_heap_number_from_bits::<{ AllocationType::ReadOnly as u8 }, Isolate>(
                factory as *mut FactoryBase<Factory>,
                UNDEFINED_NAN_INT64,
            )
            .deref(),
        );
        Self::set_hole_nan_value(
            this,
            FactoryBase::<Factory>::new_heap_number_from_bits::<{ AllocationType::ReadOnly as u8 }, Isolate>(
                factory as *mut FactoryBase<Factory>,
                HOLE_NAN_INT64,
            )
            .deref(),
        );
        Self::set_infinity_value(
            this,
            FactoryBase::<Factory>::new_heap_number_read_only(factory as *mut FactoryBase<Factory>, f64::INFINITY)
                .deref(),
        );
        Self::set_minus_infinity_value(
            this,
            FactoryBase::<Factory>::new_heap_number_read_only(factory as *mut FactoryBase<Factory>, -f64::INFINITY)
                .deref(),
        );
        true
    }

    pub unsafe fn create_read_only_objects(this: *mut Self) -> bool {
        let _initial_objects_handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let factory = Isolate::factory(Self::isolate(this));
        let roots = ReadOnlyRoots::from_heap(this);
        let mut obj = TaggedHeapObject::new();
        // Heap Numbers that generated code never compares against, so their
        // addresses need not fit an arm64 immediate.
        Self::set_max_safe_integer(
            this,
            FactoryBase::<Factory>::new_heap_number_read_only(factory as *mut FactoryBase<Factory>, MAX_SAFE_INTEGER)
                .deref(),
        );
        Self::set_max_uint_32(
            this,
            FactoryBase::<Factory>::new_heap_number_read_only(factory as *mut FactoryBase<Factory>, MAX_UINT32 as f64)
                .deref(),
        );
        Self::set_smi_min_value(
            this,
            FactoryBase::<Factory>::new_heap_number_read_only(
                factory as *mut FactoryBase<Factory>,
                SMI_MIN_VALUE as f64,
            )
            .deref(),
        );
        Self::set_smi_max_value_plus_one(
            this,
            FactoryBase::<Factory>::new_heap_number_read_only(
                factory as *mut FactoryBase<Factory>,
                0.0 - SMI_MIN_VALUE as f64,
            )
            .deref(),
        );
        let alloc_ = Self::allocate_raw(
            this,
            TaggedArrayBaseArrayList::size_for(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.array_list_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        // Unchecked to skip failing checks since required roots are uninitialized.
        TaggedArrayBaseArrayList::set_capacity(
            unchecked_cast_heap_object::<Tagged<ArrayList>>(obj).arrow() as *mut TaggedArrayBaseArrayList,
            0,
        );
        ArrayList::set_length(unchecked_cast_heap_object::<Tagged<ArrayList>>(obj).arrow(), 0);
        Self::set_empty_array_list(this, unchecked_cast_heap_object::<Tagged<ArrayList>>(obj));
        let alloc_ = Self::allocate_raw(
            this,
            <TaggedArrayBase<ObjectBoilerplateDescription, Object>>::size_for(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.object_boilerplate_description_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        <TaggedArrayBase<ObjectBoilerplateDescription, Object>>::set_capacity(
            cast::<TaggedHeapObject, Tagged<ObjectBoilerplateDescription>, ObjectBoilerplateDescription, HeapObject>(
                obj,
            )
            .arrow() as *mut TaggedArrayBase<ObjectBoilerplateDescription, Object>,
            0,
        );
        ObjectBoilerplateDescription::set_backing_store_size(
            cast::<TaggedHeapObject, Tagged<ObjectBoilerplateDescription>, ObjectBoilerplateDescription, HeapObject>(
                obj,
            )
            .arrow(),
            0,
        );
        ObjectBoilerplateDescription::set_flags(
            cast::<TaggedHeapObject, Tagged<ObjectBoilerplateDescription>, ObjectBoilerplateDescription, HeapObject>(
                obj,
            )
            .arrow(),
            0,
        );
        Self::set_empty_object_boilerplate_description(
            this,
            cast::<TaggedHeapObject, Tagged<ObjectBoilerplateDescription>, ObjectBoilerplateDescription, HeapObject>(
                obj,
            ),
        );
        // Empty array boilerplate description
        let alloc_ = Self::allocate_raw(
            this,
            size_of::<ArrayBoilerplateDescription>() as i32,
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return false;
        }
        let witness = AllocationWitness::new(obj, roots, AllocationType::ReadOnly);
        let p = HeapObject::operator_new(size_of::<ArrayBoilerplateDescription>(), &raw const witness)
            as *mut ArrayBoilerplateDescription;
        ArrayBoilerplateDescription::construct(
            p,
            &raw const witness,
            ElementsKind::PACKED_SMI_ELEMENTS,
            <Tagged<FixedArrayBase>>::from_tagged_fixed_array(roots.empty_fixed_array()),
        );
        Self::set_empty_array_boilerplate_description(this, <Tagged<ArrayBoilerplateDescription>>::from_ptr(p));
        // Empty arrays.
        if !Self::allocate_raw(
            this,
            <TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>>::size_for(0),
            AllocationType::ReadOnly,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        )
        .to::<TaggedHeapObject, HeapObject>(&raw mut obj)
        {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(roots.closure_feedback_cell_array_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(
            cast::<TaggedHeapObject, Tagged<ClosureFeedbackCellArray>, ClosureFeedbackCellArray, HeapObject>(obj)
                .arrow() as *mut FixedArrayBase,
            0,
        );
        Self::set_empty_closure_feedback_cell_array(
            this,
            cast::<TaggedHeapObject, Tagged<ClosureFeedbackCellArray>, ClosureFeedbackCellArray, HeapObject>(obj),
        );
        // Allocate the empty SwissNameDictionary
        let empty_swiss_property_dictionary = Factory::create_canonical_empty_swiss_name_dictionary(factory);
        Self::set_empty_swiss_property_dictionary(this, empty_swiss_property_dictionary.deref());
        Self::static_roots_ensure_allocated_size(
            this,
            DirectHandle::<HeapObject>::from_direct_handle_swiss_name_dictionary(empty_swiss_property_dictionary),
            8 * TAGGED_SIZE,
        );
        Map::set_constructor_function_index(
            roots.bigint_map().base.arrow(),
            ContextField::BIGINT_FUNCTION_INDEX as i32,
        );
        for entry in rt::each(
            (*NOT_IMPORTANT_CONSTANT_STRING_TABLE.p()).begin(),
            (*NOT_IMPORTANT_CONSTANT_STRING_TABLE.p()).end(),
        ) {
            let str_ = DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::internalize_string_u8::<Isolate>(
                    factory as *mut FactoryBase<Factory>,
                    one_byte_vector_with_length((*entry).contents.data(), (*entry).contents.size()),
                ),
            );
            *RootsTable::index_mut(Self::roots_table(this), (*entry).index) =
                HeapObject::ptr(str_.arrow().arrow().arrow() as *const HeapObject);
        }
        // Finish initializing oddballs after creating the string table.
        Oddball::finish_initialization(
            roots.undefined_value().base.arrow() as *mut Oddball,
            <Tagged<String>>::from_tagged_internalized_string(roots.undefined_string()),
            TaggedNumber::from_tagged_read_only::<HeapNumber>(roots.undefined_nan_value()),
            <Tagged<String>>::from_tagged_internalized_string(roots.undefined_string()),
        );
        Oddball::finish_initialization(
            roots.null_value().base.arrow() as *mut Oddball,
            <Tagged<String>>::from_tagged_internalized_string(roots.null_string()),
            TaggedNumber::from_tagged_smi(Smi::zero()),
            <Tagged<String>>::from_tagged_internalized_string(roots.object_string_2()),
        );
        Oddball::finish_initialization(
            roots.true_value().base.arrow() as *mut Oddball,
            <Tagged<String>>::from_tagged_internalized_string(roots.true_string()),
            TaggedNumber::from_tagged_smi(Smi::from_int(1)),
            <Tagged<String>>::from_tagged_internalized_string(roots.boolean_string_2()),
        );
        Oddball::finish_initialization(
            roots.false_value().base.arrow() as *mut Oddball,
            <Tagged<String>>::from_tagged_internalized_string(roots.false_string()),
            TaggedNumber::from_tagged_smi(Smi::zero()),
            <Tagged<String>>::from_tagged_internalized_string(roots.boolean_string_2()),
        );
        {
            let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
            // not used
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::karray_buffer_wasm_memory_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kcall_site_info_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kclass_fields_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kclass_positions_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kdetached_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kerror_end_pos_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kerror_message_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kerror_script_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kerror_stack_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kerror_start_pos_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kfrozen_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kinterpreter_trampoline_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::knative_context_index_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::knonextensible_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kpromise_debug_message_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kpromise_forwarding_handler_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kpromise_handled_by_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kpromise_awaited_by_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kregexp_result_regexp_input_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kregexp_result_regexp_last_index_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::ksealed_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::ktemplate_literal_function_literal_id_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::ktemplate_literal_slot_id_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kwasm_cross_instance_call_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kwasm_exception_tag_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kwasm_exception_values_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kwasm_uncatchable_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kwasm_debug_proxy_cache_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_private_symbol(
                Isolate::factory(Self::isolate(this)),
                AllocationType::ReadOnly,
            ));
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kwasm_debug_proxy_names_symbol) =
                HeapObject::ptr(symbol.arrow().arrow().arrow() as *const HeapObject);
        }
        {
            let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
            // not used
            let async_iterator_symbol =
                DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
            let async_iterator_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Symbol.asyncIterator".as_ptr(),
                    __size: 20,
                    _of: std::marker::PhantomData,
                },
            ));
            Symbol::set_description(
                async_iterator_symbol.arrow().arrow().arrow(),
                TaggedStringUnion::from_tagged::<String>(async_iterator_symbold.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kasync_iterator_symbol) =
                HeapObject::ptr(async_iterator_symbol.arrow().arrow().arrow() as *const HeapObject);
            let intl_fallback_symbol =
                DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
            let intl_fallback_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"IntlLegacyConstructedSymbol".as_ptr(),
                    __size: 27,
                    _of: std::marker::PhantomData,
                },
            ));
            Symbol::set_description(
                intl_fallback_symbol.arrow().arrow().arrow(),
                TaggedStringUnion::from_tagged::<String>(intl_fallback_symbold.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kintl_fallback_symbol) =
                HeapObject::ptr(intl_fallback_symbol.arrow().arrow().arrow() as *const HeapObject);
            let match_symbol =
                DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
            let match_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Symbol.match".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ));
            Symbol::set_description(
                match_symbol.arrow().arrow().arrow(),
                TaggedStringUnion::from_tagged::<String>(match_symbold.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kmatch_symbol) =
                HeapObject::ptr(match_symbol.arrow().arrow().arrow() as *const HeapObject);
            let search_symbol =
                DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
            let search_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Symbol.search".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
            ));
            Symbol::set_description(
                search_symbol.arrow().arrow().arrow(),
                TaggedStringUnion::from_tagged::<String>(search_symbold.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::ksearch_symbol) =
                HeapObject::ptr(search_symbol.arrow().arrow().arrow() as *const HeapObject);
            let unscopables_symbol =
                DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
            let unscopables_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Symbol.unscopables".as_ptr(),
                    __size: 18,
                    _of: std::marker::PhantomData,
                },
            ));
            Symbol::set_description(
                unscopables_symbol.arrow().arrow().arrow(),
                TaggedStringUnion::from_tagged::<String>(unscopables_symbold.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kunscopables_symbol) =
                HeapObject::ptr(unscopables_symbol.arrow().arrow().arrow() as *const HeapObject);
            let dispose_symbol =
                DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
            let dispose_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Symbol.dispose".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
            ));
            Symbol::set_description(
                dispose_symbol.arrow().arrow().arrow(),
                TaggedStringUnion::from_tagged::<String>(dispose_symbold.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kdispose_symbol) =
                HeapObject::ptr(dispose_symbol.arrow().arrow().arrow() as *const HeapObject);
            let async_dispose_symbol =
                DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
            let async_dispose_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Symbol.asyncDispose".as_ptr(),
                    __size: 19,
                    _of: std::marker::PhantomData,
                },
            ));
            Symbol::set_description(
                async_dispose_symbol.arrow().arrow().arrow(),
                TaggedStringUnion::from_tagged::<String>(async_dispose_symbold.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kasync_dispose_symbol) =
                HeapObject::ptr(async_dispose_symbol.arrow().arrow().arrow() as *const HeapObject);
            // not used
            let has_instance_symbol =
                DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
            let has_instance_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Symbol.hasInstance".as_ptr(),
                    __size: 18,
                    _of: std::marker::PhantomData,
                },
            ));
            Symbol::set_is_well_known_symbol(has_instance_symbol.arrow().arrow().arrow(), true);
            Symbol::set_description(
                has_instance_symbol.arrow().arrow().arrow(),
                TaggedStringUnion::from_tagged::<String>(has_instance_symbold.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::khas_instance_symbol) =
                HeapObject::ptr(has_instance_symbol.arrow().arrow().arrow() as *const HeapObject);
            let to_string_tag_symbol =
                DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
            let to_string_tag_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Symbol.toStringTag".as_ptr(),
                    __size: 18,
                    _of: std::marker::PhantomData,
                },
            ));
            Symbol::set_is_well_known_symbol(to_string_tag_symbol.arrow().arrow().arrow(), true);
            Symbol::set_description(
                to_string_tag_symbol.arrow().arrow().arrow(),
                TaggedStringUnion::from_tagged::<String>(to_string_tag_symbold.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            *RootsTable::index_mut(Self::roots_table(this), RootIndex::kto_string_tag_symbol) =
                HeapObject::ptr(to_string_tag_symbol.arrow().arrow().arrow() as *const HeapObject);
            // Mark "Interesting Symbols" appropriately.
            Symbol::set_is_interesting_symbol(to_string_tag_symbol.arrow().arrow().arrow(), true);
        }
        // not used
        Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Symbol.iterator".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
        );
        Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Symbol.matchAll".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
        );
        Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Symbol.replace".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
        );
        Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Symbol.species".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
        );
        Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Symbol.split".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
        );
        // not used
        Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Symbol.toPrimitive".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
        );
        // not used
        Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Symbol.isConcatSpreadable".as_ptr(),
                __size: 25,
                _of: std::marker::PhantomData,
            },
        );
        // not used
        let constructor_string = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"constructor".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
        ));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::kconstructor_string) =
            HeapObject::ptr(constructor_string.arrow().arrow().arrow() as *const HeapObject);
        let next_string = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"next".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        ));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::knext_string) =
            HeapObject::ptr(next_string.arrow().arrow().arrow() as *const HeapObject);
        let resolve_string = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"resolve".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::kresolve_string) =
            HeapObject::ptr(resolve_string.arrow().arrow().arrow() as *const HeapObject);
        let then_string = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"then".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        ));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::kthen_string) =
            HeapObject::ptr(then_string.arrow().arrow().arrow() as *const HeapObject);
        let value_of_string = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"valueOf".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ));
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::kvalueOf_string) =
            HeapObject::ptr(value_of_string.arrow().arrow().arrow() as *const HeapObject);
        // not used
        let iterator_symbol =
            DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
        let iterator_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Symbol.iterator".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
        ));
        Symbol::set_description(
            iterator_symbol.arrow().arrow().arrow(),
            TaggedStringUnion::from_tagged::<String>(iterator_symbold.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::kiterator_symbol) =
            HeapObject::ptr(iterator_symbol.arrow().arrow().arrow() as *const HeapObject);
        let match_all_symbol =
            DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
        let match_all_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Symbol.matchAll".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
        ));
        Symbol::set_description(
            match_all_symbol.arrow().arrow().arrow(),
            TaggedStringUnion::from_tagged::<String>(match_all_symbold.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::kmatch_all_symbol) =
            HeapObject::ptr(match_all_symbol.arrow().arrow().arrow() as *const HeapObject);
        let replace_symbol =
            DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
        let replace_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Symbol.replace".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
        ));
        Symbol::set_description(
            replace_symbol.arrow().arrow().arrow(),
            TaggedStringUnion::from_tagged::<String>(replace_symbold.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::kreplace_symbol) =
            HeapObject::ptr(replace_symbol.arrow().arrow().arrow() as *const HeapObject);
        let species_symbol =
            DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
        let species_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Symbol.species".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
        ));
        Symbol::set_description(
            species_symbol.arrow().arrow().arrow(),
            TaggedStringUnion::from_tagged::<String>(species_symbold.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::kspecies_symbol) =
            HeapObject::ptr(species_symbol.arrow().arrow().arrow() as *const HeapObject);
        let split_symbol = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
        let split_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Symbol.split".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
        ));
        Symbol::set_description(
            split_symbol.arrow().arrow().arrow(),
            TaggedStringUnion::from_tagged::<String>(split_symbold.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ksplit_symbol) =
            HeapObject::ptr(split_symbol.arrow().arrow().arrow() as *const HeapObject);
        // not used
        let to_primitive_symbol =
            DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
        let to_primitive_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Symbol.toPrimitive".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
        ));
        Symbol::set_description(
            to_primitive_symbol.arrow().arrow().arrow(),
            TaggedStringUnion::from_tagged::<String>(to_primitive_symbold.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::kto_primitive_symbol) =
            HeapObject::ptr(to_primitive_symbol.arrow().arrow().arrow() as *const HeapObject);
        // not used
        let is_concat_spreadable_symbol =
            DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::ReadOnly));
        let is_concat_spreadable_symbold = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Symbol.isConcatSpreadable".as_ptr(),
                __size: 25,
                _of: std::marker::PhantomData,
            },
        ));
        Symbol::set_is_well_known_symbol(is_concat_spreadable_symbol.arrow().arrow().arrow(), true);
        Symbol::set_description(
            is_concat_spreadable_symbol.arrow().arrow().arrow(),
            TaggedStringUnion::from_tagged::<String>(is_concat_spreadable_symbold.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::kis_concat_spreadable_symbol) =
            HeapObject::ptr(is_concat_spreadable_symbol.arrow().arrow().arrow() as *const HeapObject);
        // Mark "Interesting Symbols" appropriately.
        Symbol::set_is_interesting_symbol(to_primitive_symbol.arrow().arrow().arrow(), true);
        ReadOnlyRoots::verify_name_for_protectors_pages(&raw const roots);
        let slow_element_dictionary =
            DirectHandle::<NumberDictionary>::from_handle(HashTable::<NumberDictionary, NumberDictionaryShape>::make(
                Self::isolate(this),
                1,
                AllocationType::ReadOnly,
                MinimumCapacity::USE_CUSTOM_MINIMUM_CAPACITY,
            ));
        Self::set_empty_slow_element_dictionary(this, slow_element_dictionary.deref());
        let empty_symbol_table = DirectHandle::<RegisteredSymbolTable>::from_handle(HashTable::<
            RegisteredSymbolTable,
            RegisteredSymbolTableShape,
        >::make(
            Self::isolate(this),
            1,
            AllocationType::ReadOnly,
            MinimumCapacity::USE_CUSTOM_MINIMUM_CAPACITY,
        ));
        Self::set_empty_symbol_table(this, empty_symbol_table.deref());
        // Allocate the empty OrderedHashMap.
        let empty_ordered_hash_map = DirectHandle::<OrderedHashMap>::from_handle(
            OrderedHashMap::allocate_empty(Self::isolate(this), AllocationType::ReadOnly).to_handle_checked(),
        );
        Self::set_empty_ordered_hash_map(this, empty_ordered_hash_map.deref());
        // Allocate the empty OrderedHashSet.
        let empty_ordered_hash_set = DirectHandle::<OrderedHashSet>::from_handle(
            OrderedHashSet::allocate_empty(Self::isolate(this), AllocationType::ReadOnly).to_handle_checked(),
        );
        Self::set_empty_ordered_hash_set(this, empty_ordered_hash_set.deref());
        // Allocate the empty FeedbackMetadata.
        let empty_feedback_metadata =
            DirectHandle::<FeedbackMetadata>::from_handle(FactoryBase::<Factory>::new_feedback_metadata::<Isolate>(
                factory as *mut FactoryBase<Factory>,
                0,
                0,
                AllocationType::ReadOnly,
            ));
        Self::set_empty_feedback_metadata(this, empty_feedback_metadata.deref());
        // Canonical scope arrays.
        let global_this_binding = ScopeInfo::create_global_this_binding(Self::isolate(this));
        Self::set_global_this_binding_scope_info(this, global_this_binding.deref());
        let empty_function = ScopeInfo::create_for_empty_function(Self::isolate(this));
        Self::set_empty_function_scope_info(this, empty_function.deref());
        let native_scope_info = ScopeInfo::create_for_native_context(Self::isolate(this));
        Self::set_native_scope_info(this, native_scope_info.deref());
        let shadow_realm_scope_info = ScopeInfo::create_for_shadow_realm_native_context(Self::isolate(this));
        Self::set_shadow_realm_scope_info(this, shadow_realm_scope_info.deref());
        // Allocate FeedbackCell for builtins.
        let many_closures_cell = Factory::new_many_closures_cell(factory, AllocationType::ReadOnly);
        Self::set_many_closures_cell(this, many_closures_cell.deref());
        // Allocate and initialize table for preallocated number strings.
        {
            let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
            let preallocated_number_string_table = FactoryBase::<Factory>::new_fixed_array(
                factory as *mut FactoryBase<Factory>,
                PREALLOCATED_NUMBER_STRING_TABLE_SIZE,
                AllocationType::ReadOnly,
                AllocationHint::new(),
            );
            rt::local!(arr, [i8; 16]);
            let buffer = Vector::<i8>::with_data(arr as *mut i8, rt::len(arr));
            const { assert!(PREALLOCATED_NUMBER_STRING_TABLE_SIZE >= 10) };
            for i in 0..10i32 {
                let root_index = RootsTable::single_character_string_index(b'0' as i32 + i);
                let str_ = cast::<TaggedObject, Tagged<String>, String, Object>(
                    Factory::read_only_roots(factory).object_at(root_index),
                );
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    preallocated_number_string_table.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                    TaggedObject::from_tagged_impl(str_.base.base),
                    DEFAULT_MODE,
                );
            }
            // This code duplicates FactoryBase::SmiToNumber.
            for i in 10..PREALLOCATED_NUMBER_STRING_TABLE_SIZE {
                let string = int_to_string_view(i as i32, buffer);
                let str_ = Handle::<String>::from_handle::<InternalizedString>(
                    FactoryBase::<Factory>::internalize_string(factory as *mut FactoryBase<Factory>, string),
                );
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    preallocated_number_string_table.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i,
                    TaggedObject::from_tagged_impl(str_.deref().base.base),
                    DEFAULT_MODE,
                );
            }
            Self::set_preallocated_number_string_table(this, preallocated_number_string_table.deref());
        }
        let make_hole = CreateReadOnlyObjectsClosure { this_: this, roots, factory };
        // Set up the hole values in one range
        Self::set_the_hole_value(
            this,
            unchecked_cast_2::<Hole, Tagged<TheHole>>(CreateReadOnlyObjectsClosure::call(&raw const make_hole)),
        );
        Self::set_property_cell_hole_value(
            this,
            unchecked_cast_2::<Hole, Tagged<PropertyCellHole>>(CreateReadOnlyObjectsClosure::call(
                &raw const make_hole,
            )),
        );
        Self::set_hash_table_hole_value(
            this,
            unchecked_cast_2::<Hole, Tagged<HashTableHole>>(CreateReadOnlyObjectsClosure::call(&raw const make_hole)),
        );
        Self::set_promise_hole_value(
            this,
            unchecked_cast_2::<Hole, Tagged<PromiseHole>>(CreateReadOnlyObjectsClosure::call(&raw const make_hole)),
        );
        Self::set_tdz_hole_value(
            this,
            unchecked_cast_2::<Hole, Tagged<TdzHole>>(CreateReadOnlyObjectsClosure::call(&raw const make_hole)),
        );
        Self::set_uninitialized_value(
            this,
            unchecked_cast_2::<Hole, Tagged<UninitializedHole>>(CreateReadOnlyObjectsClosure::call(
                &raw const make_hole,
            )),
        );
        Self::set_arguments_marker(
            this,
            unchecked_cast_2::<Hole, Tagged<ArgumentsMarker>>(CreateReadOnlyObjectsClosure::call(&raw const make_hole)),
        );
        Self::set_termination_exception(
            this,
            unchecked_cast_2::<Hole, Tagged<TerminationException>>(CreateReadOnlyObjectsClosure::call(
                &raw const make_hole,
            )),
        );
        Self::set_exception(
            this,
            unchecked_cast_2::<Hole, Tagged<ExceptionHole>>(CreateReadOnlyObjectsClosure::call(&raw const make_hole)),
        );
        Self::set_optimized_out(
            this,
            unchecked_cast_2::<Hole, Tagged<OptimizedOut>>(CreateReadOnlyObjectsClosure::call(&raw const make_hole)),
        );
        Self::set_stale_register(
            this,
            unchecked_cast_2::<Hole, Tagged<StaleRegister>>(CreateReadOnlyObjectsClosure::call(&raw const make_hole)),
        );
        // Initialize marker objects used during compilation.
        Self::set_self_reference_marker(
            this,
            unchecked_cast_2::<Hole, Tagged<SelfReferenceMarker>>(CreateReadOnlyObjectsClosure::call(
                &raw const make_hole,
            )),
        );
        Self::set_basic_block_counters_marker(
            this,
            unchecked_cast_2::<Hole, Tagged<BasicBlockCountersMarker>>(CreateReadOnlyObjectsClosure::call(
                &raw const make_hole,
            )),
        );
        // Allocate an unmappable WasmNull.
        let wasm_null_obj =
            ReadOnlySpace::allocate_raw_unmappable_allocation((*this).read_only_space, 0, WasmNull::SIZE)
                .to_object_checked();
        Self::set_wasm_null(this, unchecked_cast_heap_object::<Tagged<WasmNull>>(wasm_null_obj));
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateReadOnlyObjectsClosure {
    pub this_: *mut Heap,
    pub roots: ReadOnlyRoots,
    pub factory: *mut Factory,
}

impl CreateReadOnlyObjectsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Tagged<Hole> {
        let hole_obj = ReadOnlySpace::allocate_raw_unmappable_allocation(
            (*(*this).this_).read_only_space,
            size_of::<TaggedMember<Map>>() as i32,
            Hole::PAYLOAD_SIZE,
        )
        .to_object_checked();
        HeapObject::set_map_after_allocation::<Isolate>(
            hole_obj.arrow(),
            Heap::isolate((*this).this_),
            <Tagged<Map>>::from_tagged_read_only((*this).roots.hole_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        // No need to initialize the payload since it's either empty or unmapped.
        cast::<TaggedHeapObject, Tagged<Hole>, Hole, HeapObject>(hole_obj)
    }
}

impl Heap {
    pub unsafe fn create_mutable_api_objects(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        Self::set_message_listeners(this, ArrayList::make_isolate(Self::isolate(this), 2, AllocationType::Old).deref());
    }

    //
    // Support for the API.
    //

    pub unsafe fn create_read_only_api_objects(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        // Make sure read only heap layout does not depend on the size of
        // external_pointer fields.
        let max_possible_interceptor_info_size: i32 = 3 * TAGGED_SIZE + 9 * SYSTEM_POINTER_SIZE;
        let mut info = Factory::new_interceptor_info(
            Isolate::factory(Self::isolate(this)),
            InterceptorKind::Named,
            AllocationType::ReadOnly,
        );
        Self::set_noop_named_interceptor_info(this, info.deref());
        Self::static_roots_ensure_allocated_size(
            this,
            DirectHandle::<HeapObject>::from_direct_handle_interceptor_info(info),
            max_possible_interceptor_info_size,
        );
        info = Factory::new_interceptor_info(
            Isolate::factory(Self::isolate(this)),
            InterceptorKind::Indexed,
            AllocationType::ReadOnly,
        );
        Self::set_noop_indexed_interceptor_info(this, info.deref());
        Self::static_roots_ensure_allocated_size(
            this,
            DirectHandle::<HeapObject>::from_direct_handle_interceptor_info(info),
            max_possible_interceptor_info_size,
        );
    }

    pub unsafe fn create_initial_mutable_objects(this: *mut Self) {
        let _initial_objects_handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let factory = Isolate::factory(Self::isolate(this));
        let roots = ReadOnlyRoots::from_heap(this);
        // There's no "current microtask" in the beginning.
        Self::set_current_microtask(this, roots.undefined_value().base.base);
        Self::set_weak_refs_keep_during_job(this, roots.undefined_value().base.base);
        Self::set_public_symbol_table(
            this,
            <Tagged<RegisteredSymbolTable>>::from_tagged_read_only(roots.empty_symbol_table()),
        );
        Self::set_api_symbol_table(
            this,
            <Tagged<RegisteredSymbolTable>>::from_tagged_read_only(roots.empty_symbol_table()),
        );
        Self::set_api_private_symbol_table(
            this,
            <Tagged<RegisteredSymbolTable>>::from_tagged_read_only(roots.empty_symbol_table()),
        );
        Self::set_smi_string_cache(
            this,
            SmiStringCache::make(Self::isolate(this), SmiStringCache::INITIAL_SIZE).deref(),
        );
        Self::set_double_string_cache(
            this,
            DoubleStringCache::make(Self::isolate(this), DoubleStringCache::INITIAL_SIZE).deref(),
        );
        // We only need pointer identity comparisons with valid BigInts, so any
        // non-BigInt will do as initializer value.
        Self::set_cached_bigint_divisor(this, TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base));
        Self::set_next_cached_bigint_divisor(
            this,
            TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
        );
        // Unchecked to skip failing checks since required roots are uninitialized.
        Self::set_basic_block_profiling_data(
            this,
            <Tagged<ArrayList>>::from_tagged_read_only(roots.unchecked_empty_array_list()),
        );
        // Allocate regexp caches.
        Self::set_string_split_cache(
            this,
            FactoryBase::<Factory>::new_fixed_array(
                factory as *mut FactoryBase<Factory>,
                ResultsCache::REGEXP_RESULTS_CACHE_SIZE as u32,
                AllocationType::Old,
                AllocationHint::new(),
            )
            .deref(),
        );
        // Allocated on first use, see ensure_regexp_split_cache.
        Self::set_regexp_split_cache(this, <Tagged<FixedArray>>::from_tagged_read_only(roots.empty_fixed_array()));
        Self::set_regexp_multiple_cache(
            this,
            FactoryBase::<Factory>::new_fixed_array(
                factory as *mut FactoryBase<Factory>,
                ResultsCache::REGEXP_RESULTS_CACHE_SIZE as u32,
                AllocationType::Old,
                AllocationHint::new(),
            )
            .deref(),
        );
        Self::set_regexp_match_global_atom_cache(
            this,
            FactoryBase::<Factory>::new_fixed_array(
                factory as *mut FactoryBase<Factory>,
                ResultsCacheMatchGlobalAtom::SIZE as u32,
                AllocationType::Old,
                AllocationHint::new(),
            )
            .deref(),
        );
        Self::set_detached_contexts(
            this,
            <Tagged<WeakArrayList>>::from_tagged_read_only(roots.empty_weak_array_list()),
        );
        Self::set_feedback_vectors_for_profiling_tools(
            this,
            TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
        );
        Self::set_functions_marked_for_manual_optimization(
            this,
            TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
        );
        Self::set_functions_marked_for_disabled_eager_inlining(
            this,
            TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
        );
        Self::set_shared_wasm_memories(
            this,
            <Tagged<WeakArrayList>>::from_tagged_read_only(roots.empty_weak_array_list()),
        );
        Self::set_locals_block_list_cache(this, roots.undefined_value().base.base);
        Self::set_wasm_canonical_rtts(
            this,
            <Tagged<WeakFixedArray>>::from_tagged_read_only(roots.empty_weak_fixed_array()),
        );
        Self::set_wasm_shared_canonical_rtts(
            this,
            <Tagged<WeakFixedArray>>::from_tagged_read_only(roots.empty_weak_fixed_array()),
        );
        Self::set_script_list(this, <Tagged<WeakArrayList>>::from_tagged_read_only(roots.empty_weak_array_list()));
        Self::set_materialized_objects(
            this,
            FactoryBase::<Factory>::new_fixed_array(
                factory as *mut FactoryBase<Factory>,
                0,
                AllocationType::Old,
                AllocationHint::new(),
            )
            .deref(),
        );
        // Handling of script id generation is in Heap::next_script_id().
        Self::set_last_script_id(this, Smi::from_int(UnboundScript::NO_SCRIPT_ID));
        Self::set_last_debugging_id(this, Smi::from_int(DebugInfo::NO_DEBUGGING_ID));
        Self::set_last_stack_trace_id(this, Smi::zero());
        Self::set_next_template_serial_number(this, Smi::from_int(TemplateInfo::UNINITIALIZED_SERIAL_NUMBER));
        // Allocate the empty script.
        let script = DirectHandle::<Script>::from_handle(FactoryBase::<Factory>::new_script(
            factory as *mut FactoryBase<Factory>,
            DirectHandleUndefinedString::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                factory as *mut FactoryBase<Factory>,
            )),
            ScriptEventType::Create,
        ));
        Script::set_type(script.arrow().arrow().arrow(), ScriptType::Native);
        // This is used for exceptions thrown with no stack frames. Such exceptions
        // can be shared everywhere.
        Script::set_origin_options(
            script.arrow().arrow().arrow(),
            ScriptOriginOptions::with_is_shared_cross_origin(true, false, false, false),
        );
        Self::set_empty_script(this, script.deref());
        // Protectors
        Self::set_array_buffer_detaching_protector(this, Factory::new_protector(factory).deref());
        Self::set_array_buffer_mutable_protector(this, Factory::new_protector(factory).deref());
        Self::set_array_iterator_protector(this, Factory::new_protector(factory).deref());
        Self::set_array_species_protector(this, Factory::new_protector(factory).deref());
        Self::set_no_date_time_configuration_change_protector(this, Factory::new_protector(factory).deref());
        Self::set_is_concat_spreadable_protector(this, Factory::new_protector(factory).deref());
        Self::set_map_iterator_protector(this, Factory::new_protector(factory).deref());
        Self::set_no_elements_protector(this, Factory::new_protector(factory).deref());
        Self::set_mega_dom_protector(this, Factory::new_protector(factory).deref());
        Self::set_no_profiling_protector(this, Factory::new_protector(factory).deref());
        Self::set_no_undetectable_objects_protector(this, Factory::new_protector(factory).deref());
        Self::set_promise_hook_protector(this, Factory::new_protector(factory).deref());
        Self::set_promise_resolve_protector(this, Factory::new_protector(factory).deref());
        Self::set_promise_species_protector(this, Factory::new_protector(factory).deref());
        Self::set_promise_then_protector(this, Factory::new_protector(factory).deref());
        Self::set_regexp_species_protector(this, Factory::new_protector(factory).deref());
        Self::set_set_iterator_protector(this, Factory::new_protector(factory).deref());
        Self::set_string_iterator_protector(this, Factory::new_protector(factory).deref());
        Self::set_string_length_protector(this, Factory::new_protector(factory).deref());
        Self::set_string_wrapper_to_primitive_protector(this, Factory::new_protector(factory).deref());
        Self::set_number_string_not_regexp_like_protector(this, Factory::new_protector(factory).deref());
        Self::set_typed_array_species_protector(this, Factory::new_protector(factory).deref());
        Self::set_serialized_objects(this, roots.empty_fixed_array().base.base);
        Self::set_serialized_global_proxy_sizes(
            this,
            <Tagged<FixedArray>>::from_tagged_read_only(roots.empty_fixed_array()),
        );
        // Evaluate the hash values which will then be cached in the strings.
        Name::ensure_hash(
            FactoryBase::<Factory>::zero_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            )
            .arrow()
            .arrow() as *mut Name,
        );
        Name::ensure_hash(
            FactoryBase::<Factory>::one_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            )
            .arrow()
            .arrow() as *mut Name,
        );
        // Initialize builtins constants table.
        Self::set_builtins_constants_table(
            this,
            <Tagged<FixedArray>>::from_tagged_read_only(roots.empty_fixed_array()),
        );
        // Initialize descriptor cache.
        DescriptorLookupCache::clear(Isolate::descriptor_lookup_cache((*this).isolate));
        // Initialize compilation cache.
        CompilationCache::clear(Isolate::compilation_cache((*this).isolate));
        // Error.stack accessor callbacks and their SharedFunctionInfos:
        let mut function_template = ApiNatives::create_accessor_function_template_info(
            (*this).isolate,
            Some(Accessors::error_stack_getter),
            0,
            SideEffectType::HasSideEffect,
        );
        FunctionTemplateInfo::seal_and_prepare_for_promotion_to_read_only((*this).isolate, function_template);
        Self::set_error_stack_getter_fun_template(this, function_template.deref());
        function_template = ApiNatives::create_accessor_function_template_info(
            (*this).isolate,
            Some(Accessors::error_stack_setter),
            1,
            SideEffectType::HasSideEffectToReceiver,
        );
        FunctionTemplateInfo::seal_and_prepare_for_promotion_to_read_only((*this).isolate, function_template);
        Self::set_error_stack_setter_fun_template(this, function_template.deref());
        // Create internal SharedFunctionInfos.
        // Async functions:
        let mut info = create_shared_function_info(
            Self::isolate(this),
            builtin::AsyncFunctionAwaitRejectClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_function_await_reject_closure_shared_fun(this, info.deref());
        info = create_shared_function_info(
            Self::isolate(this),
            builtin::AsyncFunctionAwaitResolveClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_function_await_resolve_closure_shared_fun(this, info.deref());
        // Async generators:
        let mut info = create_shared_function_info(
            Self::isolate(this),
            builtin::AsyncGeneratorAwaitResolveClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_generator_await_resolve_closure_shared_fun(this, info.deref());
        info = create_shared_function_info(
            Self::isolate(this),
            builtin::AsyncGeneratorAwaitRejectClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_generator_await_reject_closure_shared_fun(this, info.deref());
        info = create_shared_function_info(
            Self::isolate(this),
            builtin::AsyncGeneratorYieldWithAwaitResolveClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_generator_yield_with_await_resolve_closure_shared_fun(this, info.deref());
        info = create_shared_function_info(
            Self::isolate(this),
            builtin::AsyncGeneratorReturnResolveClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_generator_return_resolve_closure_shared_fun(this, info.deref());
        info = create_shared_function_info(
            Self::isolate(this),
            builtin::AsyncGeneratorReturnClosedResolveClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_generator_return_closed_resolve_closure_shared_fun(this, info.deref());
        info = create_shared_function_info(
            Self::isolate(this),
            builtin::AsyncGeneratorReturnClosedRejectClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_generator_return_closed_reject_closure_shared_fun(this, info.deref());
        // AsyncIterator:
        let mut info = create_shared_function_info(
            (*this).isolate,
            builtin::AsyncIteratorValueUnwrap,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_iterator_value_unwrap_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::AsyncIteratorPrototypeAsyncDisposeResolveClosure,
            0,
            FunctionKind::NormalFunction,
        );
        Self::set_async_iterator_prototype_async_dispose_resolve_closure_shared_fun(this, info.deref());
        // AsyncFromSyncIterator:
        let mut info = create_shared_function_info(
            (*this).isolate,
            builtin::AsyncFromSyncIteratorCloseSyncAndRethrow,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_async_from_sync_iterator_close_sync_and_rethrow_shared_fun(this, info.deref());
        // Promises:
        let mut info = create_shared_function_info(
            (*this).isolate,
            builtin::PromiseCapabilityDefaultResolve,
            1,
            FunctionKind::ConciseMethod,
        );
        SharedFunctionInfo::set_native(info.arrow().arrow().arrow(), true);
        SharedFunctionInfo::set_function_map_index(
            info.arrow().arrow().arrow(),
            ContextField::FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX as i32,
        );
        Self::set_promise_capability_default_resolve_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::PromiseCapabilityDefaultReject,
            1,
            FunctionKind::ConciseMethod,
        );
        SharedFunctionInfo::set_native(info.arrow().arrow().arrow(), true);
        SharedFunctionInfo::set_function_map_index(
            info.arrow().arrow().arrow(),
            ContextField::FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX as i32,
        );
        Self::set_promise_capability_default_reject_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::PromiseGetCapabilitiesExecutor,
            2,
            FunctionKind::NormalFunction,
        );
        Self::set_promise_get_capabilities_executor_shared_fun(this, info.deref());
        // Promises / finally:
        let mut info = create_shared_function_info(
            Self::isolate(this),
            builtin::PromiseThenFinally,
            1,
            FunctionKind::NormalFunction,
        );
        SharedFunctionInfo::set_native(info.arrow().arrow().arrow(), true);
        Self::set_promise_then_finally_shared_fun(this, info.deref());
        info = create_shared_function_info(
            Self::isolate(this),
            builtin::PromiseCatchFinally,
            1,
            FunctionKind::NormalFunction,
        );
        SharedFunctionInfo::set_native(info.arrow().arrow().arrow(), true);
        Self::set_promise_catch_finally_shared_fun(this, info.deref());
        info = create_shared_function_info(
            Self::isolate(this),
            builtin::PromiseValueThunkFinally,
            0,
            FunctionKind::NormalFunction,
        );
        Self::set_promise_value_thunk_finally_shared_fun(this, info.deref());
        info = create_shared_function_info(
            Self::isolate(this),
            builtin::PromiseThrowerFinally,
            0,
            FunctionKind::NormalFunction,
        );
        Self::set_promise_thrower_finally_shared_fun(this, info.deref());
        // Promise combinators:
        let mut info = create_shared_function_info(
            (*this).isolate,
            builtin::PromiseAllResolveElementClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_promise_all_resolve_element_closure_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::PromiseAllSettledResolveElementClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_promise_all_settled_resolve_element_closure_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::PromiseAllSettledRejectElementClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_promise_all_settled_reject_element_closure_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::PromiseAnyRejectElementClosure,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_promise_any_reject_element_closure_shared_fun(this, info.deref());
        // ProxyRevoke:
        let mut info =
            create_shared_function_info((*this).isolate, builtin::ProxyRevoke, 0, FunctionKind::NormalFunction);
        Self::set_proxy_revoke_shared_fun(this, info.deref());
        // ShadowRealm:
        let mut info = create_shared_function_info(
            (*this).isolate,
            builtin::ShadowRealmImportValueFulfilled,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_shadow_realm_import_value_fulfilled_shared_fun(this, info.deref());
        // SourceTextModule:
        let mut info = create_shared_function_info(
            (*this).isolate,
            builtin::CallAsyncModuleFulfilled,
            0,
            FunctionKind::NormalFunction,
        );
        Self::set_source_text_module_execute_async_module_fulfilled_sfi(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::CallAsyncModuleRejected,
            0,
            FunctionKind::NormalFunction,
        );
        Self::set_source_text_module_execute_async_module_rejected_sfi(this, info.deref());
        // Array.fromAsync:
        let mut info = create_shared_function_info(
            (*this).isolate,
            builtin::ArrayFromAsyncIterableOnFulfilled,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_array_from_async_iterable_on_fulfilled_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::ArrayFromAsyncIterableOnRejected,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_array_from_async_iterable_on_rejected_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::ArrayFromAsyncArrayLikeOnFulfilled,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_array_from_async_array_like_on_fulfilled_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::ArrayFromAsyncArrayLikeOnRejected,
            1,
            FunctionKind::NormalFunction,
        );
        Self::set_array_from_async_array_like_on_rejected_shared_fun(this, info.deref());
        // Async Disposable Stack
        let mut info = create_shared_function_info(
            (*this).isolate,
            builtin::AsyncDisposableStackOnFulfilled,
            0,
            FunctionKind::NormalFunction,
        );
        Self::set_async_disposable_stack_on_fulfilled_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::AsyncDisposableStackOnRejected,
            0,
            FunctionKind::NormalFunction,
        );
        Self::set_async_disposable_stack_on_rejected_shared_fun(this, info.deref());
        info = create_shared_function_info(
            (*this).isolate,
            builtin::AsyncDisposeFromSyncDispose,
            0,
            FunctionKind::NormalFunction,
        );
        Self::set_async_dispose_from_sync_dispose_shared_fun(this, info.deref());
        // Trusted roots:
        // TODO(saelo): these would ideally be read-only and shared, but we currently
        // don't have a trusted RO space.
        Self::set_empty_trusted_byte_array(
            this,
            TrustedByteArray::make::<Isolate>((*this).isolate, 0, AllocationType::Trusted).deref(),
        );
        Self::set_empty_trusted_fixed_array(
            this,
            TrustedFixedArray::make::<Isolate>((*this).isolate, 0, AllocationType::Trusted).deref(),
        );
        Self::set_empty_trusted_weak_fixed_array(
            this,
            TrustedWeakFixedArray::make::<Isolate>((*this).isolate, 0).deref(),
        );
        Self::set_empty_protected_fixed_array(this, ProtectedFixedArray::make::<Isolate>((*this).isolate, 0).deref());
        Self::set_empty_protected_weak_fixed_array(
            this,
            ProtectedWeakFixedArray::make::<Isolate>((*this).isolate, 0).deref(),
        );
        Self::set_empty_wasm_dispatch_table(
            this,
            Factory::new_wasm_dispatch_table(
                Isolate::factory((*this).isolate),
                0,
                WASM_FUNC_REF.base.to_canonical_value_type(),
            )
            .deref(),
        );
        Self::set_js_to_wasm_wrappers(this, Self::empty_protected_weak_fixed_array(this));
    }

    pub unsafe fn create_internal_accessor_info_objects(this: *mut Self) {
        let isolate = Self::isolate(this);
        let _scope = rt::scoped(HandleScope::new(isolate));
        // not used
        let mut accessor_info = Accessors::make_arguments_iterator_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArgumentsIteratorAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_array_length_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArrayLengthAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_bound_function_length_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::BoundFunctionLengthAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_bound_function_name_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::BoundFunctionNameAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_function_name_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionNameAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_function_length_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionLengthAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_function_prototype_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionPrototypeAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_module_namespace_entry_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ModuleNamespaceEntryAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_string_length_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::StringLengthAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_value_unavailable_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::ValueUnavailableAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_wrapped_function_length_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WrappedFunctionLengthAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_wrapped_function_name_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::WrappedFunctionNameAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        accessor_info = Accessors::make_instantiate_lazy_closure_info(isolate);
        *RootsTable::index_mut(Self::roots_table(this), RootIndex::InstantiateLazyClosureAccessor) =
            HeapObject::ptr(accessor_info.arrow().arrow().arrow() as *const HeapObject);
        // not used
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArgumentsIteratorAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArgumentsIteratorAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArrayLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::ArrayLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::BoundFunctionLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::BoundFunctionLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::BoundFunctionNameAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::BoundFunctionNameAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionNameAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionNameAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionPrototypeAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::FunctionPrototypeAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::ModuleNamespaceEntryAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::ModuleNamespaceEntryAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::StringLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::StringLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::ValueUnavailableAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::ValueUnavailableAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::WrappedFunctionLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::WrappedFunctionLengthAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::WrappedFunctionNameAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::WrappedFunctionNameAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::InstantiateLazyClosureAccessor),
            ))
            .arrow(),
            SideEffectType::HasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedObject::with_o(
                *RootsTable::index_mut(Self::roots_table(this), RootIndex::InstantiateLazyClosureAccessor),
            ))
            .arrow(),
            SideEffectType::HasSideEffectToReceiver,
        );
    }
}
