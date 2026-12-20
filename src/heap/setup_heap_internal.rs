// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/setup-heap-internal.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::kSmiMinValue;
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_object::side_effect_type;
use crate::include::v8_script::UnboundScript;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string_view::basic_string_view;
use crate::opaque::ClearFreedMemoryModeTag;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::bit_field::{
    BitField_bool_22_1, BitField_i32_0_10, BitField_i32_29_3, base_kShift_185f4, base_kShift_445f6, base_kShift_a1b38,
};
use crate::src::base::logging::{CmpEQImpl_usize_usize, CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{OneByteVector_usize, base_Vector_02473};
use crate::src::builtins::accessors::Accessors;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::copies::src::base::logging::CmpEQImpl_GCEpoch_ref_GCEpoch_ref;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::common::globals::{
    AllocationHint, AllocationType, USE_CUSTOM_MINIMUM_CAPACITY, allocation_type, interceptor_kind, kAdapt,
    kHoleNanInt64, kInitialGCEpoch, kMaxSafeInteger, kMaxUInt32, kPreallocatedNumberStringTableSize, kRelaxedStore,
    kSystemPointerSize, kTaggedAligned, kTaggedSize, kUndefinedNanInt64, language_mode, script_event_type,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandle_Union_String__Undefined, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::allocation_result::{AllocationResult, allocation_origin};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::new_spaces::NewSpace_vtable;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::init::setup_isolate::SetupIsolateDelegate;
use crate::src::numbers::conversions::IntToStringView;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_UncheckedCast_T_244_a746d,
    internal_UncheckedCast_Tagged_HeapObject_244_eea31, internal_UncheckedCast_Tagged_Object_244_56155,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextCell};
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache, descriptor_array_fast_iterable_state};
use crate::src::objects::dictionary::{NameDictionary, NumberDictionary, NumberDictionaryShape};
use crate::src::objects::elements_kind::{
    ElementsKind, HOLEY_DOUBLE_ELEMENTS, PACKED_SMI_ELEMENTS, TERMINAL_FAST_ELEMENTS_KIND,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata};
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase_ArrayList_Object_HeapObject,
    TaggedArrayBase_FixedArray_Object, TaggedArrayBase_WeakArrayList_c721, TaggedArrayBase_WeakFixedArray_MaybeObject,
    TaggedArrayBase_bc34, TaggedArrayBase_ebc1, TrustedFixedArray, TrustedWeakFixedArray, WeakArrayList,
    WeakFixedArray, kDefaultMode,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase_ByteArray_u8, TrustedByteArray};
use crate::src::objects::foreign::{Foreign, TrustedForeign};
use crate::src::objects::function_kind::{FunctionKind, function_kind};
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
use crate::src::objects::map::{Map, Map_Bits1, Map_Bits2, Map_Bits3};
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode, kVariableSizeSentinel};
use crate::src::objects::oddball::{Boolean, False, Null, Oddball, True, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::kInvalidEnumCacheSentinel;
use crate::src::objects::scope_info::{ScopeInfo, ScopeInfo_Flags};
use crate::src::objects::script::{Script, script_type};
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
    String_, ThinString, UncachedExternalString,
};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{
    Tagged_9f24, Tagged_HeapObject, Tagged_Number, Tagged_Object, Tagged_Union_Smi_Cell,
    Tagged_Union_String__Undefined, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::TaggedMember_Map;
use crate::src::objects::templates::{DictionaryTemplateInfo, FunctionTemplateInfo, ObjectTemplateInfo, TemplateInfo};
use crate::src::objects::turbofan_types::{
    TurbofanBitsetType, TurbofanHeapConstantType, TurbofanOtherNumberConstantType, TurbofanRangeType, TurbofanUnionType,
};
use crate::src::objects::turboshaft_types::{
    TurboshaftFloat64RangeType, TurboshaftWord32RangeType, TurboshaftWord64RangeType,
};
use crate::src::objects::union::JSAny;
use crate::src::regexp::regexp::{ResultsCache, ResultsCache_MatchGlobalAtom};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable, root_index};
use crate::src::wasm::value_type::kWasmFuncRef;
use crate::src::wasm::wasm_objects::{
    WasmCapiFunctionData, WasmContinuationObject, WasmExportedFunctionData, WasmFastApiCallData, WasmFuncRef,
    WasmImportData, WasmInternalFunction, WasmNull, WasmResumeData, WasmStackObject, WasmStringViewIter,
    WasmSuspenderObject, WasmTrustedInstanceData,
};

pub unsafe fn CreateSharedFunctionInfo(
    isolate: *mut Isolate,
    builtin: Builtin,
    len: i32,
    kind: FunctionKind,
) -> DirectHandle<SharedFunctionInfo> {
    let shared =
        DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(Factory::NewSharedFunctionInfoForBuiltin(
            Isolate::factory(isolate),
            MaybeDirectHandle::<String_>::new_T_263::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            builtin,
            len,
            kAdapt,
            kind,
        ));
    SharedFunctionInfo::set_language_mode(
        shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        language_mode::kStrict,
    );
    shared
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantStringInit {
    pub contents: basic_string_view<i8, char_traits_i8>,
    pub index: RootIndex,
}

pub static kImportantConstantStringTable: rt::Const<initializer_list<ConstantStringInit>> =
    rt::Const::new(initializer_list::<ConstantStringInit> {
        __begin_: kImportantConstantStringTable_value.p() as *const ConstantStringInit,
        __size_: 8,
    });

pub static kImportantConstantStringTable_value: rt::Const<[ConstantStringInit; 8]> = rt::Const::new([
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
        index: root_index::kempty_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"prototype".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kprototype_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"name".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kname_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"length".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::klength_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"enumerable".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kenumerable_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"configurable".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kconfigurable_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"value".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kvalue_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"writable".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kwritable_string,
    },
]);

pub static kNotImportantConstantStringTable: rt::Const<initializer_list<ConstantStringInit>> =
    rt::Const::new(initializer_list::<ConstantStringInit> {
        __begin_: kNotImportantConstantStringTable_value.p() as *const ConstantStringInit,
        __size_: 715,
    });

pub static kNotImportantConstantStringTable_value: rt::Const<[ConstantStringInit; 715]> = rt::Const::new([
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"adoptText".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kadoptText_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"approximatelySign".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
        index: root_index::kapproximatelySign_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"baseName".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kbaseName_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"accounting".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kaccounting_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"breakType".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kbreakType_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"calendars".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcalendars_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"cardinal".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcardinal_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"caseFirst".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcaseFirst_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"ceil".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kceil_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"compare".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcompare_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"collation".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcollation_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"collations".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcollations_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"compact".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcompact_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"compactDisplay".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcompactDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"currency".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcurrency_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"currencyDisplay".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcurrencyDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"currencySign".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcurrencySign_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"dateStyle".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdateStyle_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"dateTimeField".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdateTimeField_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"dayPeriod".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdayPeriod_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"daysDisplay".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdaysDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"decimal".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdecimal_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"dialect".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdialect_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"digital".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdigital_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"endRange".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kendRange_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"engineering".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kengineering_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"exceptZero".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kexceptZero_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"expand".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kexpand_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"exponentInteger".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        index: root_index::kexponentInteger_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"exponentMinusSign".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
        index: root_index::kexponentMinusSign_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"exponentSeparator".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
        index: root_index::kexponentSeparator_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"fallback".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kfallback_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"first".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kfirst_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"firstDay".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kfirstDay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"firstDayOfWeek".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::kfirstDayOfWeek_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"floor".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kfloor_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"format".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kformat_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"formatMatcher".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        index: root_index::kformatMatcher_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"fraction".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kfraction_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"fractionalDigits".as_ptr(),
            __size_: 16,
            _of: std::marker::PhantomData,
        },
        index: root_index::kfractionalDigits_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"fractionalSecond".as_ptr(),
            __size_: 16,
            _of: std::marker::PhantomData,
        },
        index: root_index::kfractionalSecond_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"full".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kfull_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"granularity".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kgranularity_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"grapheme".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kgrapheme_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"group".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kgroup_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"h11".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::kh11_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"h12".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::kh12_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"h23".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::kh23_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"h24".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::kh24_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"halfCeil".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::khalfCeil_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"halfEven".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::khalfEven_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"halfExpand".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::khalfExpand_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"halfFloor".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::khalfFloor_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"halfTrunc".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::khalfTrunc_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"hour12".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::khour12_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"hourCycle".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::khourCycle_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"hourCycles".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::khourCycles_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"hoursDisplay".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::khoursDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"ideo".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kideo_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"ignorePunctuation".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
        index: root_index::kignorePunctuation_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Invalid Date".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kInvalid_Date_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"integer".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kinteger_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"isWordLike".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kisWordLike_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"kana".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kkana_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"language".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::klanguage_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"languageDisplay".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        index: root_index::klanguageDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"lessPrecision".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        index: root_index::klessPrecision_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"letter".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kletter_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"list".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::klist_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"literal".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kliteral_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"locale".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::klocale_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"localeMatcher".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        index: root_index::klocaleMatcher_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"loose".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kloose_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"lower".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::klower_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"ltr".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::kltr_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"maximumFractionDigits".as_ptr(),
            __size_: 21,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmaximumFractionDigits_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"maximumSignificantDigits".as_ptr(),
            __size_: 24,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmaximumSignificantDigits_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"microsecondsDisplay".as_ptr(),
            __size_: 19,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmicrosecondsDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"millisecondsDisplay".as_ptr(),
            __size_: 19,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmillisecondsDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"min2".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmin2_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"minimalDays".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kminimalDays_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"minimumFractionDigits".as_ptr(),
            __size_: 21,
            _of: std::marker::PhantomData,
        },
        index: root_index::kminimumFractionDigits_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"minimumIntegerDigits".as_ptr(),
            __size_: 20,
            _of: std::marker::PhantomData,
        },
        index: root_index::kminimumIntegerDigits_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"minimumSignificantDigits".as_ptr(),
            __size_: 24,
            _of: std::marker::PhantomData,
        },
        index: root_index::kminimumSignificantDigits_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"-0".as_ptr(),
            __size_: 2,
            _of: std::marker::PhantomData,
        },
        index: root_index::kminus_0,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"minusSign".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kminusSign_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"minutesDisplay".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::kminutesDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"monthsDisplay".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmonthsDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"morePrecision".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmorePrecision_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"nan".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::knan_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"nanosecondsDisplay".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
        index: root_index::knanosecondsDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"narrowSymbol".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::knarrowSymbol_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"negative".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::knegative_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"never".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::knever_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"none".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::knone_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"notation".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::knotation_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"normal".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::knormal_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"numberingSystem".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        index: root_index::knumberingSystem_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"numberingSystems".as_ptr(),
            __size_: 16,
            _of: std::marker::PhantomData,
        },
        index: root_index::knumberingSystems_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"numeric".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::knumeric_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"ordinal".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kordinal_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"percentSign".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kpercentSign_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"plusSign".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kplusSign_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"quarter".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kquarter_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"region".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kregion_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"relatedYear".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::krelatedYear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"roundingPriority".as_ptr(),
            __size_: 16,
            _of: std::marker::PhantomData,
        },
        index: root_index::kroundingPriority_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"rtl".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::krtl_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"scientific".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kscientific_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"secondsDisplay".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksecondsDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"segment".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksegment_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Segment Iterator".as_ptr(),
            __size_: 16,
            _of: std::marker::PhantomData,
        },
        index: root_index::kSegmentIterator_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Segments".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kSegments_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"sensitivity".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksensitivity_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"sep".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksep_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"shared".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kshared_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"signDisplay".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksignDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"standard".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kstandard_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"startRange".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kstartRange_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"strict".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kstrict_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"stripIfInteger".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::kstripIfInteger_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"style".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kstyle_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"term".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kterm_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"textInfo".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::ktextInfo_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"timeStyle".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::ktimeStyle_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"timeZones".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::ktimeZones_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"trailingZeroDisplay".as_ptr(),
            __size_: 19,
            _of: std::marker::PhantomData,
        },
        index: root_index::ktrailingZeroDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"trunc".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::ktrunc_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"2-digit".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::ktwo_digit_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"type".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::ktype_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"unknown".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kunknown_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"upper".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kupper_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"usage".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kusage_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"useGrouping".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kuseGrouping_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"unitDisplay".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kunitDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"variants".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kvariants_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"weekday".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kweekday_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"weekend".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kweekend_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"weeksDisplay".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kweeksDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"weekInfo".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kweekInfo_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"yearName".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kyearName_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"yearsDisplay".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kyearsDisplay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: b"\0\0".as_ptr() as *const i8,
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_nul_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x01".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_soh_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x02".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_stx_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x03".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_etx_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x04".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_eot_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x05".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_enq_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x06".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_ack_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x07".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_bel_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x08".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_bs_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\t".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_ht_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\n".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_lf_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x0b".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_vt_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x0c".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_ff_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\r".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_cr_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x0e".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_so_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x0f".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_si_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x10".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_dle_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x11".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_dc1_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x12".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_dc2_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x13".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_dc3_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x14".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_dc4_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x15".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_nak_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x16".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_syn_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x17".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_etb_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x18".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_can_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x19".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_em_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x1a".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_sub_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x1b".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_esc_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x1c".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_fs_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x1d".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_gs_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x1e".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_rs_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x1f".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_us_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c" ".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kspace_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"!".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kexclamation_mark_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\"".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdouble_quotes_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"#".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::khash_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"$".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdollar_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"%".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kpercent_sign_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"&".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kampersand_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"'".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksingle_quote_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"(".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kopen_parenthesis_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c")".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kclose_parenthesis_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"*".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kasterisk_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"+".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kplus_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c",".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcomma_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"-".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kminus_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c".".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdot_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"/".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kslash_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"0".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kzero_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"1".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kone_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"2".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::ktwo_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"3".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kthree_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"4".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kfour_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"5".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kfive_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"6".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksix_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"7".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kseven_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"8".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::keight_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"9".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::knine_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c":".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcolon_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c";".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksemicolon_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"<".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kless_than_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"=".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kequals_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c">".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kgreater_than_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"?".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kquestion_mark_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"@".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kat_sign_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"A".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kA_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"B".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kB_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"C".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kC_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"D".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kD_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"E".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kE_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"F".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kF_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"G".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kG_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"H".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kH_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"I".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kI_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"J".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kJ_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"K".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kK_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"L".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kL_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"M".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kM_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"N".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kN_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"O".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kO_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"P".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kP_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Q".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kQ_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"R".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kR_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"S".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kS_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"T".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kT_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"U".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kU_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"V".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kV_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"W".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kW_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"X".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kX_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Y".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kY_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Z".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kZ_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"[".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kopen_bracket_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\\".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kbackslash_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"]".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kclose_bracket_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"^".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcaret_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"_".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kunderscore_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"`".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kbacktick_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"a".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::ka_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"b".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kb_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"c".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kc_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"d".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kd_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"e".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::ke_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"f".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kf_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"g".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kg_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"h".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kh_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"i".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::ki_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"j".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kj_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"k".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kk_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"l".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kl_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"m".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::km_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"n".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kn_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"o".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::ko_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"p".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kp_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"q".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kq_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"r".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kr_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"s".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::ks_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"t".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kt_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"u".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::ku_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"v".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kv_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"w".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kw_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"x".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kx_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"y".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::ky_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"z".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kz_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"{".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kopen_brace_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"|".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kpipe_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"}".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kclose_brace_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"~".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::ktilde_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x7f".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::kascii_del_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x80".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_80_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x81".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_81_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x82".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_82_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x83".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_83_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x84".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_84_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x85".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_85_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x86".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_86_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x87".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_87_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x88".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_88_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x89".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_89_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x8a".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_8a_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x8b".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_8b_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x8c".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_8c_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x8d".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_8d_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x8e".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_8e_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x8f".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_8f_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x90".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_90_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x91".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_91_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x92".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_92_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x93".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_93_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x94".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_94_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x95".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_95_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x96".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_96_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x97".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_97_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x98".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_98_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x99".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_99_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x9a".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_9a_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x9b".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_9b_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x9c".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_9c_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x9d".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_9d_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x9e".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_9e_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\x9f".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_9f_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xa0".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_a0_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xa1".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_a1_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xa2".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_a2_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xa3".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_a3_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xa4".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_a4_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xa5".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_a5_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xa6".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_a6_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xa7".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_a7_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xa8".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_a8_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xa9".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_a9_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xaa".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_aa_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xab".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_ab_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xac".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_ac_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xad".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_ad_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xae".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_ae_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xaf".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_af_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xb0".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_b0_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xb1".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_b1_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xb2".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_b2_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xb3".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_b3_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xb4".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_b4_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xb5".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_b5_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xb6".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_b6_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xb7".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_b7_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xb8".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_b8_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xb9".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_b9_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xba".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_ba_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xbb".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_bb_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xbc".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_bc_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xbd".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_bd_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xbe".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_be_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xbf".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_bf_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xc0".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_c0_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xc1".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_c1_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xc2".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_c2_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xc3".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_c3_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xc4".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_c4_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xc5".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_c5_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xc6".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_c6_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xc7".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_c7_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xc8".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_c8_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xc9".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_c9_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xca".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_ca_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xcb".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_cb_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xcc".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_cc_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xcd".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_cd_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xce".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_ce_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xcf".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_cf_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xd0".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_d0_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xd1".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_d1_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xd2".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_d2_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xd3".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_d3_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xd4".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_d4_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xd5".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_d5_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xd6".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_d6_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xd7".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_d7_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xd8".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_d8_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xd9".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_d9_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xda".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_da_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xdb".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_db_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xdc".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_dc_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xdd".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_dd_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xde".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_de_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xdf".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_df_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xe0".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_e0_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xe1".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_e1_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xe2".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_e2_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xe3".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_e3_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xe4".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_e4_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xe5".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_e5_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xe6".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_e6_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xe7".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_e7_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xe8".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_e8_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xe9".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_e9_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xea".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_ea_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xeb".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_eb_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xec".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_ec_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xed".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_ed_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xee".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_ee_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xef".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_ef_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xf0".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_f0_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xf1".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_f1_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xf2".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_f2_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xf3".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_f3_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xf4".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_f4_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xf5".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_f5_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xf6".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_f6_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xf7".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_f7_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xf8".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_f8_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xf9".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_f9_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xfa".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_fa_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xfb".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_fb_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xfc".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_fc_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xfd".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_fd_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xfe".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_fe_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"\xff".as_ptr(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
        index: root_index::klatin1_ff_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"add".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::kadd_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"AggregateError".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::kAggregateError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"alphabet".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kalphabet_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"always".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kalways_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"anonymous".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kanonymous_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"apply".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kapply_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Arguments".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kArguments_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"arguments".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::karguments_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"[object Arguments]".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
        index: root_index::karguments_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Array".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kArray_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"[object Array]".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::karray_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"ArrayBuffer".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kArrayBuffer_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Array Iterator".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::kArrayIterator_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"as".as_ptr(),
            __size_: 2,
            _of: std::marker::PhantomData,
        },
        index: root_index::kas_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"assert".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kassert_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"async".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kasync_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"auto".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kauto_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"BigInt64Array".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        index: root_index::kBigInt64Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"BigInt".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kBigInt_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"bigint".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kbigint_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"BigUint64Array".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::kBigUint64Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"bind".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kbind_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"blank".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kblank_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Boolean".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kBoolean_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"boolean".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kboolean_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"[object Boolean]".as_ptr(),
            __size_: 16,
            _of: std::marker::PhantomData,
        },
        index: root_index::kboolean_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"bound ".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kbound__string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"buffer".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kbuffer_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"byteLength".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kbyte_length_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"byteOffset".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kbyte_offset_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"calendar".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcalendar_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"calendarId".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcalendarId_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"calendarName".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcalendarName_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"callee".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcallee_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"caller".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcaller_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"cause".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcause_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"character".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcharacter_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"code".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcode_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"column".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcolumn_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"CompileError".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kCompileError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"<computed>".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcomputed_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"conjunction".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kconjunction_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"console".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kconsole_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"constrain".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kconstrain_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"construct".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kconstruct_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"current".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kcurrent_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Date".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kDate_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"[object Date]".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdate_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"dateAdd".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdateAdd_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"dateFromFields".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdateFromFields_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"dateUntil".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdateUntil_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"day".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::kday_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"dayOfWeek".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdayOfWeek_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"dayOfYear".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdayOfYear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"days".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdays_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"daysInMonth".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdaysInMonth_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"daysInWeek".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdaysInWeek_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"daysInYear".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdaysInYear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"default".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdefault_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"defer".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdefer_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Deferred Module".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        index: root_index::kDeferred_Module_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"defineProperty".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdefineProperty_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"deleteProperty".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdeleteProperty_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"detached".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdetached_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"direction".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdirection_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"disambiguation".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdisambiguation_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"disjunction".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdisjunction_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"disposed".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdisposed_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"done".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdone_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c".brand".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdot_brand_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c".catch".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdot_catch_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c".default".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdot_default_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c".for".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdot_for_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c".generator_object".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdot_generator_object_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c".home_object".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdot_home_object_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c".new.target".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdot_new_target_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c".repl_result".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdot_repl_result_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c".result".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdot_result_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c".static_home_object".as_ptr(),
            __size_: 19,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdot_static_home_object_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c".switch_tag".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdot_switch_tag_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c".this_function".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdot_this_function_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"dotAll".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kdotAll_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"element".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kelement_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"epochMilliseconds".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
        index: root_index::kepochMilliseconds_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"epochNanoseconds".as_ptr(),
            __size_: 16,
            _of: std::marker::PhantomData,
        },
        index: root_index::kepochNanoseconds_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"era".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::kera_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"eraYear".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::keraYear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Error".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"error".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kerror_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"[object Error]".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::kerror_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"errors".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kerrors_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"eval".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::keval_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"EvalError".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kEvalError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"exception".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kexception_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"exec".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kexec_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"false".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kfalse_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"fields".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kfields_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"FinalizationRegistry".as_ptr(),
            __size_: 20,
            _of: std::marker::PhantomData,
        },
        index: root_index::kFinalizationRegistry_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"flags".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kflags_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Float16Array".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kFloat16Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Float32Array".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kFloat32Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Float64Array".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kFloat64Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"fractionalSecondDigits".as_ptr(),
            __size_: 22,
            _of: std::marker::PhantomData,
        },
        index: root_index::kfractionalSecondDigits_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"from".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kfrom_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"function () { [native code] }".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
        index: root_index::kfunction_native_code_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Function.prototype.apply".as_ptr(),
            __size_: 24,
            _of: std::marker::PhantomData,
        },
        index: root_index::kFunction_prototype_apply_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Function.prototype.call".as_ptr(),
            __size_: 23,
            _of: std::marker::PhantomData,
        },
        index: root_index::kFunction_prototype_call_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Function".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kFunction_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"function".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kfunction_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"[object Function]".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
        index: root_index::kfunction_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Generator".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kGenerator_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"get ".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kget_space_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"get".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::kget_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"getOffsetNanosecondsFor".as_ptr(),
            __size_: 23,
            _of: std::marker::PhantomData,
        },
        index: root_index::kgetOffsetNanosecondsFor_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"getOwnPropertyDescriptor".as_ptr(),
            __size_: 24,
            _of: std::marker::PhantomData,
        },
        index: root_index::kgetOwnPropertyDescriptor_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"getPossibleInstantsFor".as_ptr(),
            __size_: 22,
            _of: std::marker::PhantomData,
        },
        index: root_index::kgetPossibleInstantsFor_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"getPrototypeOf".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::kgetPrototypeOf_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"getTimeZoneTransition".as_ptr(),
            __size_: 21,
            _of: std::marker::PhantomData,
        },
        index: root_index::kgetTimeZoneTransition_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"global".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kglobal_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"globalThis".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kglobalThis_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"groups".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kgroups_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"growable".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kgrowable_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"has".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::khas_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"hasIndices".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::khasIndices_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"hour".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::khour_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"hours".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::khours_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"hoursInDay".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::khoursInDay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"id".as_ptr(),
            __size_: 2,
            _of: std::marker::PhantomData,
        },
        index: root_index::kid_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"ignoreCase".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kignoreCase_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"illegal access".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::killegal_access_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"illegal argument".as_ptr(),
            __size_: 16,
            _of: std::marker::PhantomData,
        },
        index: root_index::killegal_argument_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"immutable".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kimmutable_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"index".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kindex_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"indices".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kindices_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Infinity".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kInfinity_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"infinity".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kinfinity_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"inLeapYear".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kinLeapYear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"input".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kinput_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"<instance_members_initializer>".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
        index: root_index::kinstance_members_initializer_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Int16Array".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kInt16Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Int32Array".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kInt32Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Int8Array".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kInt8Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"isExtensible".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kisExtensible_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"iso8601".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kiso8601_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"isoDay".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kisoDay_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"isoHour".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kisoHour_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"isoMicrosecond".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::kisoMicrosecond_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"isoMillisecond".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::kisoMillisecond_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"isoMinute".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kisoMinute_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"isoMonth".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kisoMonth_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"isoNanosecond".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        index: root_index::kisoNanosecond_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"isoSecond".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kisoSecond_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"isoYear".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kisoYear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Iterator".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kIterator_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"jsMemoryEstimate".as_ptr(),
            __size_: 16,
            _of: std::marker::PhantomData,
        },
        index: root_index::kjsMemoryEstimate_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"jsMemoryRange".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        index: root_index::kjsMemoryRange_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"keys".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kkeys_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"largestUnit".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::klargestUnit_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"lastChunkHandling".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
        index: root_index::klast_chunk_handling_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"lastIndex".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::klastIndex_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"let".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::klet_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"line".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kline_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"linear".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::klinear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"LinkError".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kLinkError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"long".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::klong_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Map".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::kMap_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Map Iterator".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kMapIterator_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"maxByteLength".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmax_byte_length_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"medium".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmedium_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"mergeFields".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmergeFields_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"message".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmessage_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"meta".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmeta_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"microsecond".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmicrosecond_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"microseconds".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmicroseconds_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"millisecond".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmillisecond_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"milliseconds".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmilliseconds_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"-Infinity".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kminus_Infinity_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"minute".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kminute_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"minutes".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kminutes_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Module".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kModule_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"month".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmonth_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"monthCode".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmonthCode_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"monthDayFromFields".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmonthDayFromFields_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"months".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmonths_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"monthsInYear".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmonthsInYear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"multiline".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kmultiline_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"NaN".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::kNaN_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"nanosecond".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::knanosecond_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"nanoseconds".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::knanoseconds_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"narrow".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::knarrow_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"native".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::knative_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"NFC".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::kNFC_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"NFD".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::kNFD_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"NFKC".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kNFKC_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"NFKD".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kNFKD_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"not-equal".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::knot_equal_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"null".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::knull_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"[object Null]".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        index: root_index::knull_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Number".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kNumber_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"number".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::knumber_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"[object Number]".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        index: root_index::knumber_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Object.prototype".as_ptr(),
            __size_: 16,
            _of: std::marker::PhantomData,
        },
        index: root_index::kObject_prototype_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Object".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kObject_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"object".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kobject_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"[object Object]".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        index: root_index::kobject_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"offset".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::koffset_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"offsetNanoseconds".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
        index: root_index::koffsetNanoseconds_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"ok".as_ptr(),
            __size_: 2,
            _of: std::marker::PhantomData,
        },
        index: root_index::kok_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"other".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kother_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"overflow".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::koverflow_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"ownKeys".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kownKeys_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"percent".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kpercent_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"plainDate".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kplainDate_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"plainTime".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kplainTime_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"position".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kposition_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"preventExtensions".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
        index: root_index::kpreventExtensions_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"#constructor".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kprivate_constructor_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Promise".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kPromise_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"promise".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kpromise_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"__proto__".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kproto_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"proxy".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kproxy_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Proxy".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kProxy_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"(?:)".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kquery_colon_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"RangeError".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kRangeError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"rawJSON".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kraw_json_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"raw".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::kraw_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"read".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kread_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"ReferenceError".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::kReferenceError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Reflect.get".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kReflectGet_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Reflect.has".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kReflectHas_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"RegExp".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kRegExp_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"[object RegExp]".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        index: root_index::kregexp_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"reject".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kreject_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"relativeTo".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::krelativeTo_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"resizable".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kresizable_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"ResizableArrayBuffer".as_ptr(),
            __size_: 20,
            _of: std::marker::PhantomData,
        },
        index: root_index::kResizableArrayBuffer_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"return".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kreturn_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"revoke".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::krevoke_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"roundingIncrement".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
        index: root_index::kroundingIncrement_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"roundingMode".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kroundingMode_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"RuntimeError".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kRuntimeError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Script".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kScript_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"script".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kscript_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"second".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksecond_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"seconds".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kseconds_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"sentence".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksentence_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"set ".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kset_space_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Set".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::kSet_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"set".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::kset_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Set Iterator".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kSetIterator_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"setPrototypeOf".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksetPrototypeOf_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"ShadowRealm".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kShadowRealm_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"SharedArrayBuffer".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
        index: root_index::kSharedArrayBuffer_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"short".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kshort_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"sign".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksign_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"size".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksize_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"smallestUnit".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksmallestUnit_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"source".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksource_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"sourceText".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksourceText_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"stack".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kstack_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"stackTraceLimit".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        index: root_index::kstackTraceLimit_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"<static_initializer>".as_ptr(),
            __size_: 20,
            _of: std::marker::PhantomData,
        },
        index: root_index::kstatic_initializer_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"sticky".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksticky_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"String".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kString_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"string".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kstring_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"[object String]".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        index: root_index::kstring_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"suppressed".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksuppressed_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"SuppressedError".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        index: root_index::kSuppressedError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"SuspendError".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kSuspendError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Symbol.iterator".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        index: root_index::kSymbol_iterator_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Symbol.matchAll".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        index: root_index::kSymbol_match_all_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Symbol.replace".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::kSymbol_replace_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"[Symbol.species]".as_ptr(),
            __size_: 16,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksymbol_species_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Symbol.species".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        index: root_index::kSymbol_species_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Symbol.split".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::kSymbol_split_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Symbol".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::kSymbol_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"symbol".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::ksymbol_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"SyntaxError".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kSyntaxError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"target".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::ktarget_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"this".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kthis_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"throw".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kthrow_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"timed-out".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::ktimed_out_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"timeZone".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::ktimeZone_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"timeZoneId".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::ktimeZoneId_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"timeZoneName".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        index: root_index::ktimeZoneName_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"toJSON".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        index: root_index::ktoJSON_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"toString".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::ktoString_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"total".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::ktotal_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"true".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::ktrue_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"get TypedArray.prototype.length".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        index: root_index::kTypedArrayLength_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"TypeError".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kTypeError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Uint16Array".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kUint16Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Uint32Array".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kUint32Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Uint8Array".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kUint8Array_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Uint8ClampedArray".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
        index: root_index::kUint8ClampedArray_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"undefined".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        index: root_index::kundefined_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"[object Undefined]".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
        index: root_index::kundefined_to_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"unicode".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kunicode_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"unicodeSets".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        index: root_index::kunicodeSets_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"unit".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kunit_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"URIError".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        index: root_index::kURIError_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"UTC".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        },
        index: root_index::kUTC_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"WeakMap".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kWeakMap_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"WeakRef".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kWeakRef_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"WeakSet".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kWeakSet_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"WebAssembly.Exception".as_ptr(),
            __size_: 21,
            _of: std::marker::PhantomData,
        },
        index: root_index::kWebAssemblyException_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"WebAssembly.Module".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
        index: root_index::kWebAssemblyModule_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"week".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kweek_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"weekOfYear".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kweekOfYear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"weeks".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kweeks_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"with".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kwith_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"word".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kword_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"written".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        index: root_index::kwritten_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"year".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        index: root_index::kyear_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"yearMonthFromFields".as_ptr(),
            __size_: 19,
            _of: std::marker::PhantomData,
        },
        index: root_index::kyearMonthFromFields_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"yearOfWeek".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        index: root_index::kyearOfWeek_string,
    },
    ConstantStringInit {
        contents: basic_string_view::<i8, char_traits_i8> {
            __data_: c"years".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        index: root_index::kyears_string,
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTypeInit {
    pub type_: InstanceType,
    pub size: i32,
    pub index: RootIndex,
}

pub static kStringTypeTable: rt::Const<initializer_list<StringTypeInit>> =
    rt::Const::new(initializer_list::<StringTypeInit> {
        __begin_: kStringTypeTable_value.p() as *const StringTypeInit,
        __size_: 24,
    });

pub static kStringTypeTable_value: rt::Const<[StringTypeInit; 24]> = rt::Const::new([
    StringTypeInit {
        type_: instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE,
        size: kVariableSizeSentinel,
        index: root_index::kSharedSeqTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE,
        size: kVariableSizeSentinel,
        index: root_index::kSharedSeqOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SEQ_TWO_BYTE_STRING_TYPE,
        size: kVariableSizeSentinel,
        index: root_index::kSeqTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SEQ_ONE_BYTE_STRING_TYPE,
        size: kVariableSizeSentinel,
        index: root_index::kSeqOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE,
        size: kVariableSizeSentinel,
        index: root_index::kInternalizedTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE,
        size: kVariableSizeSentinel,
        index: root_index::kInternalizedOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE,
        size: size_of::<ExternalTwoByteString>() as i32,
        index: root_index::kExternalInternalizedTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE,
        size: size_of::<ExternalOneByteString>() as i32,
        index: root_index::kExternalInternalizedOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE,
        size: size_of::<UncachedExternalString>() as i32,
        index: root_index::kUncachedExternalInternalizedTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE,
        size: size_of::<UncachedExternalString>() as i32,
        index: root_index::kUncachedExternalInternalizedOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE,
        size: size_of::<UncachedExternalString>() as i32,
        index: root_index::kUncachedExternalTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE,
        size: size_of::<UncachedExternalString>() as i32,
        index: root_index::kUncachedExternalOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE,
        size: size_of::<UncachedExternalString>() as i32,
        index: root_index::kSharedUncachedExternalTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE,
        size: size_of::<UncachedExternalString>() as i32,
        index: root_index::kSharedUncachedExternalOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE,
        size: size_of::<ExternalTwoByteString>() as i32,
        index: root_index::kSharedExternalTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE,
        size: size_of::<ExternalOneByteString>() as i32,
        index: root_index::kSharedExternalOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE,
        size: size_of::<ExternalTwoByteString>() as i32,
        index: root_index::kExternalTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE,
        size: size_of::<ExternalOneByteString>() as i32,
        index: root_index::kExternalOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::CONS_TWO_BYTE_STRING_TYPE,
        size: size_of::<ConsString>() as i32,
        index: root_index::kConsTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::CONS_ONE_BYTE_STRING_TYPE,
        size: size_of::<ConsString>() as i32,
        index: root_index::kConsOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SLICED_TWO_BYTE_STRING_TYPE,
        size: size_of::<SlicedString>() as i32,
        index: root_index::kSlicedTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::SLICED_ONE_BYTE_STRING_TYPE,
        size: size_of::<SlicedString>() as i32,
        index: root_index::kSlicedOneByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::THIN_TWO_BYTE_STRING_TYPE,
        size: size_of::<ThinString>() as i32,
        index: root_index::kThinTwoByteStringMap,
    },
    StringTypeInit {
        type_: instance_types::THIN_ONE_BYTE_STRING_TYPE,
        size: size_of::<ThinString>() as i32,
        index: root_index::kThinOneByteStringMap,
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

pub static kStructTable: rt::Const<initializer_list<StructInit>> = rt::Const::new(initializer_list::<StructInit> {
    __begin_: kStructTable_value.p() as *const StructInit,
    __size_: 49,
});

pub static kStructTable_value: rt::Const<[StructInit; 49]> = rt::Const::new([
    StructInit {
        type_: instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE,
        size: 24,
        index: root_index::kPromiseFulfillReactionJobTaskMap,
    },
    StructInit {
        type_: instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE,
        size: 24,
        index: root_index::kPromiseRejectReactionJobTaskMap,
    },
    StructInit { type_: instance_types::ASYNC_RESUME_TASK_TYPE, size: 20, index: root_index::kAsyncResumeTaskMap },
    StructInit { type_: instance_types::CALLABLE_TASK_TYPE, size: 16, index: root_index::kCallableTaskMap },
    StructInit { type_: instance_types::CALLBACK_TASK_TYPE, size: 16, index: root_index::kCallbackTaskMap },
    StructInit {
        type_: instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE,
        size: 24,
        index: root_index::kPromiseResolveThenableJobTaskMap,
    },
    StructInit { type_: instance_types::ACCESS_CHECK_INFO_TYPE, size: 20, index: root_index::kAccessCheckInfoMap },
    StructInit { type_: instance_types::ACCESSOR_PAIR_TYPE, size: 12, index: root_index::kAccessorPairMap },
    StructInit {
        type_: instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE,
        size: 8,
        index: root_index::kAliasedArgumentsEntryMap,
    },
    StructInit {
        type_: instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE,
        size: 12,
        index: root_index::kArrayBoilerplateDescriptionMap,
    },
    StructInit {
        type_: instance_types::ASYNC_GENERATOR_REQUEST_TYPE,
        size: 20,
        index: root_index::kAsyncGeneratorRequestMap,
    },
    StructInit { type_: instance_types::BREAK_POINT_TYPE, size: 12, index: root_index::kBreakPointMap },
    StructInit { type_: instance_types::BREAK_POINT_INFO_TYPE, size: 12, index: root_index::kBreakPointInfoMap },
    StructInit { type_: instance_types::BYTECODE_WRAPPER_TYPE, size: 8, index: root_index::kBytecodeWrapperMap },
    StructInit { type_: instance_types::CALL_SITE_INFO_TYPE, size: 24, index: root_index::kCallSiteInfoMap },
    StructInit { type_: instance_types::CLASS_BOILERPLATE_TYPE, size: 32, index: root_index::kClassBoilerplateMap },
    StructInit { type_: instance_types::CLASS_POSITIONS_TYPE, size: 12, index: root_index::kClassPositionsMap },
    StructInit { type_: instance_types::CODE_WRAPPER_TYPE, size: 8, index: root_index::kCodeWrapperMap },
    StructInit {
        type_: instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE,
        size: 12,
        index: root_index::kDebugScriptScopeInfoMap,
    },
    StructInit { type_: instance_types::ENUM_CACHE_TYPE, size: 12, index: root_index::kEnumCacheMap },
    StructInit { type_: instance_types::ERROR_STACK_DATA_TYPE, size: 12, index: root_index::kErrorStackDataMap },
    StructInit {
        type_: instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE,
        size: 20,
        index: root_index::kForInEnumeratorHolderMap,
    },
    StructInit {
        type_: instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE,
        size: 40,
        index: root_index::kFunctionTemplateRareDataMap,
    },
    StructInit { type_: instance_types::MODULE_REQUEST_TYPE, size: 16, index: root_index::kModuleRequestMap },
    StructInit { type_: instance_types::PROMISE_CAPABILITY_TYPE, size: 16, index: root_index::kPromiseCapabilityMap },
    StructInit { type_: instance_types::PROMISE_REACTION_TYPE, size: 24, index: root_index::kPromiseReactionMap },
    StructInit {
        type_: instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE,
        size: 20,
        index: root_index::kPropertyDescriptorObjectMap,
    },
    StructInit { type_: instance_types::PROTOTYPE_INFO_TYPE, size: 40, index: root_index::kPrototypeInfoMap },
    StructInit {
        type_: instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE,
        size: 16,
        index: root_index::kPrototypeSharedClosureInfoMap,
    },
    StructInit {
        type_: instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE,
        size: 12,
        index: root_index::kRegExpBoilerplateDescriptionMap,
    },
    StructInit { type_: instance_types::REG_EXP_DATA_WRAPPER_TYPE, size: 8, index: root_index::kRegExpDataWrapperMap },
    StructInit { type_: instance_types::SCRIPT_TYPE, size: 76, index: root_index::kScriptMap },
    StructInit { type_: instance_types::SCRIPT_OR_MODULE_TYPE, size: 12, index: root_index::kScriptOrModuleMap },
    StructInit {
        type_: instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE,
        size: 32,
        index: root_index::kSourceTextModuleInfoEntryMap,
    },
    StructInit { type_: instance_types::STACK_FRAME_INFO_TYPE, size: 20, index: root_index::kStackFrameInfoMap },
    StructInit { type_: instance_types::STACK_TRACE_INFO_TYPE, size: 12, index: root_index::kStackTraceInfoMap },
    StructInit {
        type_: instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE,
        size: 12,
        index: root_index::kTemplateObjectDescriptionMap,
    },
    StructInit { type_: instance_types::TUPLE2_TYPE, size: 12, index: root_index::kTuple2Map },
    StructInit { type_: instance_types::WASM_EXCEPTION_TAG_TYPE, size: 8, index: root_index::kWasmExceptionTagMap },
    StructInit {
        type_: instance_types::ALLOCATION_SITE_TYPE,
        size: size_of::<AllocationSite>() as i32,
        index: root_index::kAllocationSiteMap,
    },
    StructInit { type_: instance_types::LOAD_HANDLER_TYPE, size: 16, index: root_index::kLoadHandler1Map },
    StructInit { type_: instance_types::LOAD_HANDLER_TYPE, size: 20, index: root_index::kLoadHandler2Map },
    StructInit { type_: instance_types::LOAD_HANDLER_TYPE, size: 24, index: root_index::kLoadHandler3Map },
    StructInit { type_: instance_types::LOAD_HANDLER_TYPE, size: 28, index: root_index::kLoadHandler4Map },
    StructInit { type_: instance_types::LOAD_HANDLER_TYPE, size: 32, index: root_index::kLoadHandler5Map },
    StructInit { type_: instance_types::STORE_HANDLER_TYPE, size: 12, index: root_index::kStoreHandler0Map },
    StructInit { type_: instance_types::STORE_HANDLER_TYPE, size: 16, index: root_index::kStoreHandler1Map },
    StructInit { type_: instance_types::STORE_HANDLER_TYPE, size: 20, index: root_index::kStoreHandler2Map },
    StructInit { type_: instance_types::STORE_HANDLER_TYPE, size: 24, index: root_index::kStoreHandler3Map },
]);

pub static SetupIsolateDelegate_write_static_roots: rt::Global<Option<unsafe fn(*mut Isolate)>> = rt::Global::new(None);

impl SetupIsolateDelegate {
    pub unsafe fn SetupHeapInternal(isolate: *mut Isolate) -> bool {
        let heap = Isolate::heap(isolate);
        if !ReadOnlyHeap::roots_init_complete(Isolate::read_only_heap(isolate)) {
            if !Heap::CreateReadOnlyHeapObjects(heap) {
                return false;
            }
            if (*SetupIsolateDelegate_write_static_roots.p()).is_some() {
                rt::known(*SetupIsolateDelegate_write_static_roots.p())(isolate);
            }
            Isolate::VerifyStaticRoots(isolate);
            ReadOnlyHeap::OnCreateRootsComplete(Isolate::read_only_heap(isolate), isolate);
        }
        {
            let this_1 = Heap::read_only_space(heap) as *const ReadOnlySpace;
            ReadOnlySpace::Size(this_1);
        }
        let res = Heap::CreateMutableHeapObjects(heap);
        res
    }
}

impl Heap {
    /// Bootstraps the object heap with the core set of objects required to run.
    /// Returns whether it succeeded.
    pub unsafe fn CreateReadOnlyHeapObjects(this: *mut Self) -> bool {
        // Create initial maps and important objects.
        if !Self::CreateEarlyReadOnlyMapsAndObjects(this) {
            return false;
        }
        if !Self::CreateImportantReadOnlyObjects(this) {
            return false;
        }
        // The read only heap is sorted such that often used objects are allocated
        // early for their compressed address to fit into 12bit arm immediates.
        if !Self::CreateLateReadOnlyNonJSReceiverMaps(this) {
            return false;
        }
        if !Self::CreateReadOnlyObjects(this) {
            return false;
        }
        // Order is important. JSReceiver maps must come after all non-JSReceiver maps
        // in RO space with a sufficiently large gap in address. Currently there are
        // no JSReceiver instances in RO space.
        //
        // See InstanceTypeChecker::kNonJsReceiverMapLimit.
        if !Self::CreateLateReadOnlyJSReceiverMaps(this) {
            return false;
        }
        Self::CreateReadOnlyApiObjects(this);
        true
    }

    pub unsafe fn CreateMutableHeapObjects(this: *mut Self) -> bool {
        let roots = ReadOnlyRoots::new(this);
        // Ensure that all young generation pages are iterable. It must be after heap
        // setup, so that the maps have been created.
        if !Self::new_space(this).is_null() {
            let this_1 = Self::new_space(this);
            ((**(this_1 as *const *const NewSpace_vtable)).MakeIterable)(this_1);
        }
        Self::CreateMutableApiObjects(this);
        // Create initial objects
        Self::CreateInitialMutableObjects(this);
        Self::CreateInternalAccessorInfoObjects(this);
        let _cmp = CmpEQImpl_GCEpoch_ref_GCEpoch_ref(kInitialGCEpoch, (*this).gc_count_);
        rt::check!(_cmp, V8_Fatal, c"kInitialGCEpoch == gc_count_");
        Self::set_native_contexts_list(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base),
        );
        Self::set_dirty_js_finalization_registries_list(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base),
        );
        Self::set_dirty_js_finalization_registries_list_tail(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base),
        );
        true
    }

    // ===========================================================================
    // Allocation methods. =======================================================
    // ===========================================================================

    /// Allocates a JS Map in the heap.
    /// Allocates contextless map in read-only or map (old) space.
    pub unsafe fn AllocateMap(
        this: *mut Self,
        allocation_type: AllocationType,
        instance_type: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
    ) -> AllocationResult {
        let mut result = Tagged_HeapObject::new();
        let allocation =
            Self::AllocateRaw(this, Map::kSize, allocation_type, allocation_origin::kRuntime, kTaggedAligned);
        if !allocation.To_HeapObject(&raw mut result) {
            return allocation;
        }
        let roots = ReadOnlyRoots::new(this);
        HeapObject::set_map_after_allocation::<Isolate>(
            result.op_arrow(),
            Self::isolate(this),
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(roots.meta_map()),
            SKIP_WRITE_BARRIER,
        );
        let map = Factory::InitializeMap(
            Isolate::factory(Self::isolate(this)),
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(result, SourceLocation::CurrentIfDebug()),
            instance_type,
            instance_size,
            elements_kind,
            inobject_properties,
            roots,
            /* during_bootstrap= */ true,
        );
        AllocationResult::FromObject(map.base)
    }
}

pub unsafe fn InitializePartialMap(
    isolate: *mut Isolate,
    map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    meta_map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    instance_type: InstanceType,
    instance_size: i32,
) {
    HeapObject::set_map_after_allocation::<Isolate>(
        map.op_arrow() as *mut HeapObject,
        isolate,
        meta_map,
        SKIP_WRITE_BARRIER,
    );
    Map::set_instance_type(map.op_arrow(), instance_type);
    Map::set_instance_size(map.op_arrow(), instance_size);
    Map::set_visitor_id(map.op_arrow(), Map::GetVisitorId(map));
    Map::set_inobject_properties_start_or_constructor_function_index(map.op_arrow(), 0);
    Map::set_prototype_validity_cell(
        map.op_arrow(),
        Tagged_Union_Smi_Cell::internal_new_Tagged_Smi_674_36c61(Map::kNoValidityCellSentinel),
        kRelaxedStore,
        UPDATE_WRITE_BARRIER,
    );
    Map::SetInObjectUnusedPropertyFields(map.op_arrow(), 0);
    Map::set_bit_field(map.op_arrow(), Map_Bits1::new(0));
    Map::set_bit_field2(map.op_arrow(), Map_Bits2::new_u8(0));
    let bit_field3 =
        (BitField_i32_0_10::base_encode_i32_4bdc3::<{ BitField_i32_0_10::base_kMax_acc10 }, { base_kShift_185f4 }>(
            kInvalidEnumCacheSentinel,
        ) | BitField_bool_22_1::base_encode_bool_2f93b::<{ base_kShift_a1b38 }>(true)
            | BitField_i32_29_3::base_encode_i32_4bdc3::<{ BitField_i32_29_3::base_kMax_8de4b }, { base_kShift_445f6 }>(
                Map::kNoSlackTracking,
            )) as i32;
    Map::set_bit_field3(map.op_arrow(), Map_Bits3::new_u32(bit_field3 as u32));
    Map::set_elements_kind(map.op_arrow(), TERMINAL_FAST_ELEMENTS_KIND);
}

impl Heap {
    /// Allocates a partial map for bootstrapping.
    pub unsafe fn AllocatePartialMap(
        this: *mut Self,
        instance_type: InstanceType,
        instance_size: i32,
    ) -> AllocationResult {
        let mut result = Tagged_Object::new();
        let allocation = Self::AllocateRaw(
            this,
            Map::kSize,
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !allocation.To_Object(&raw mut result) {
            return allocation;
        }
        // Cast<Map> cannot be used due to uninitialized map field.
        let map = internal_UncheckedCast_Tagged_Object_244_56155::<Map>(result);
        InitializePartialMap(
            Self::isolate(this),
            map,
            internal_UncheckedCast_Tagged_Object_244_56155::<Map>(Isolate::root(
                Self::isolate(this),
                root_index::kMetaMap,
            )),
            instance_type,
            instance_size,
        );
        AllocationResult::FromObject(map.base)
    }

    pub unsafe fn FinalizePartialMap(this: *mut Self, map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        let roots = ReadOnlyRoots::new(this);
        Map::set_dependent_code(
            map.op_arrow(),
            DependentCode::empty_dependent_code(&raw const roots),
            UPDATE_WRITE_BARRIER,
        );
        Map::set_raw_transitions(
            map.op_arrow(),
            Tagged_9f24::internal_new_Tagged_Smi_674_269b3(Smi::zero()),
            UPDATE_WRITE_BARRIER,
        );
        Map::SetInstanceDescriptors(
            map.op_arrow(),
            internal_Tagged_c3d49::<DescriptorArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<DescriptorArray>(
                roots.empty_descriptor_array(),
            ),
            0,
            SKIP_WRITE_BARRIER,
        );
        Map::init_prototype_and_constructor_or_back_pointer_during_bootstrap(map.op_arrow(), roots);
    }

    /// Allocates a heap object based on the map.
    pub unsafe fn Allocate(
        this: *mut Self,
        map: DirectHandle<Map>,
        allocation_type: AllocationType,
    ) -> AllocationResult {
        let size = Map::instance_size(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut result = Tagged_HeapObject::new();
        let allocation = Self::AllocateRaw(this, size, allocation_type, allocation_origin::kRuntime, kTaggedAligned);
        if !allocation.To_HeapObject(&raw mut result) {
            return allocation;
        }
        // New space objects are allocated white.
        let write_barrier_mode: WriteBarrierMode =
            if allocation_type == allocation_type::kYoung { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER };
        HeapObject::set_map_after_allocation::<Isolate>(
            result.op_arrow(),
            Self::isolate(this),
            map.internal_op_deref_const_6bcd5(),
            write_barrier_mode,
        );
        AllocationResult::FromObject(result)
    }

    pub unsafe fn CreateEarlyReadOnlyMapsAndObjects(this: *mut Self) -> bool {
        // Setup maps and objects which are used often, or used in
        // CreateImportantReadOnlyObjects.
        let roots = ReadOnlyRoots::new(this);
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

        let mut obj = Tagged_HeapObject::new();
        // We're a bit loose with raw pointers here for readability -- this is all
        // guaranteed to be safe anyway since the allocations can't cause a GC, so
        // disable gcmole in this range.
        let alloc_ = Self::AllocateRaw(
            this,
            size_of::<Undefined>() as i32,
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        let undefined_value = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Undefined>(obj);
        Self::set_undefined_value(this, undefined_value);
        let alloc_ = Self::AllocateRaw(
            this,
            size_of::<Null>() as i32,
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        let null_value = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Null>(obj);
        Self::set_null_value(this, null_value);
        let alloc_ = Self::AllocateRaw(
            this,
            SeqOneByteString::SizeFor(0),
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        let empty_string = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<InternalizedString>(obj);
        Self::set_empty_string(this, empty_string);
        let alloc_ = Self::AllocateRaw(
            this,
            size_of::<False>() as i32,
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        let false_value = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<False>(obj);
        Self::set_false_value(this, false_value);
        let alloc_ = Self::AllocateRaw(
            this,
            size_of::<True>() as i32,
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        let true_value = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<True>(obj);
        Self::set_true_value(this, true_value);
        for entry in rt::each((*kStringTypeTable.p()).begin(), (*kStringTypeTable.p()).end()) {
            let alloc_ = Self::AllocateRaw(
                this,
                Map::kSize,
                allocation_type::kReadOnly,
                allocation_origin::kRuntime,
                kTaggedAligned,
            );
            if !alloc_.To_HeapObject(&raw mut obj) {
                return false;
            }
            let mut map = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj);
            *RootsTable::op_index(Self::roots_table(this), (*entry).index) = map.base.base.ptr();
        }
        let alloc_ = Self::AllocateRaw(
            this,
            Map::kSize,
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        let symbol_map = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj);
        Self::set_symbol_map(this, symbol_map);
        let alloc_ = Self::AllocateRaw(
            this,
            Map::kSize,
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        let meta_map = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj);
        Self::set_meta_map(this, meta_map);
        // Keep HeapNumber and Oddball maps together for cheap NumberOrOddball
        // checks.
        let alloc_ = Self::AllocateRaw(
            this,
            Map::kSize,
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        let undefined_map = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj);
        Self::set_undefined_map(this, undefined_map);
        let alloc_ = Self::AllocateRaw(
            this,
            Map::kSize,
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        let null_map = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj);
        Self::set_null_map(this, null_map);
        // Keep HeapNumber and Boolean maps together for cheap NumberOrBoolean
        // checks.
        let alloc_ = Self::AllocateRaw(
            this,
            Map::kSize,
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        let boolean_map = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj);
        Self::set_boolean_map(this, boolean_map);
        // Keep HeapNumber and BigInt maps together for cheaper numerics checks.
        let alloc_ = Self::AllocateRaw(
            this,
            Map::kSize,
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        let heap_number_map = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj);
        Self::set_heap_number_map(this, heap_number_map);
        let alloc_ = Self::AllocateRaw(
            this,
            Map::kSize,
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        let bigint_map = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj);
        Self::set_bigint_map(this, bigint_map);
        // Keep FreeSpace and filler maps together for cheap
        // `IsFreeSpaceOrFiller()`.
        let alloc_ = Self::AllocateRaw(
            this,
            Map::kSize,
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        let free_space_map = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj);
        Self::set_free_space_map(this, free_space_map);
        let alloc_ = Self::AllocateRaw(
            this,
            Map::kSize,
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        let one_pointer_filler_map = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj);
        Self::set_one_pointer_filler_map(this, one_pointer_filler_map);
        let alloc_ = Self::AllocateRaw(
            this,
            Map::kSize,
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        let two_pointer_filler_map = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj);
        Self::set_two_pointer_filler_map(this, two_pointer_filler_map);
        // Then, initialise the initial maps.
        InitializePartialMap(Self::isolate(this), meta_map, meta_map, instance_types::MAP_TYPE, kVariableSizeSentinel);
        InitializePartialMap(
            Self::isolate(this),
            undefined_map,
            meta_map,
            instance_types::ODDBALL_TYPE,
            size_of::<Undefined>() as i32,
        );
        InitializePartialMap(
            Self::isolate(this),
            null_map,
            meta_map,
            instance_types::ODDBALL_TYPE,
            size_of::<Null>() as i32,
        );
        InitializePartialMap(
            Self::isolate(this),
            boolean_map,
            meta_map,
            instance_types::ODDBALL_TYPE,
            size_of::<Boolean>() as i32,
        );
        Map::SetConstructorFunctionIndex(boolean_map.op_arrow(), Context::BOOLEAN_FUNCTION_INDEX as i32);
        InitializePartialMap(
            Self::isolate(this),
            heap_number_map,
            meta_map,
            instance_types::HEAP_NUMBER_TYPE,
            size_of::<HeapNumber>() as i32,
        );
        Map::SetConstructorFunctionIndex(heap_number_map.op_arrow(), Context::NUMBER_FUNCTION_INDEX as i32);
        InitializePartialMap(
            Self::isolate(this),
            bigint_map,
            meta_map,
            instance_types::BIGINT_TYPE,
            kVariableSizeSentinel,
        );
        InitializePartialMap(
            Self::isolate(this),
            free_space_map,
            meta_map,
            instance_types::FREE_SPACE_TYPE,
            kVariableSizeSentinel,
        );
        InitializePartialMap(
            Self::isolate(this),
            one_pointer_filler_map,
            meta_map,
            instance_types::FILLER_TYPE,
            kTaggedSize,
        );
        InitializePartialMap(
            Self::isolate(this),
            two_pointer_filler_map,
            meta_map,
            instance_types::FILLER_TYPE,
            2 * kTaggedSize,
        );
        for entry in rt::each((*kStringTypeTable.p()).begin(), (*kStringTypeTable.p()).end()) {
            let mut map = internal_UncheckedCast_Tagged_Object_244_56155::<Map>(roots.object_at((*entry).index));
            InitializePartialMap(Self::isolate(this), map, meta_map, (*entry).type_, (*entry).size);
            Map::SetConstructorFunctionIndex(map.op_arrow(), Context::STRING_FUNCTION_INDEX as i32);
            // Strings change maps in-place (e.g., when internalizing them). Thus they
            // are marked unstable to let the compilers not depend on them not
            // changing.
            Map::mark_unstable(map.op_arrow());
        }
        InitializePartialMap(
            Self::isolate(this),
            symbol_map,
            meta_map,
            instance_types::SYMBOL_TYPE,
            size_of::<Symbol>() as i32,
        );
        Map::SetConstructorFunctionIndex(symbol_map.op_arrow(), Context::SYMBOL_FUNCTION_INDEX as i32);
        // Finally, initialise the non-map objects using those maps.
        let witness = AllocationWitness::new(undefined_value.base, roots, allocation_type::kReadOnly);
        Undefined::ctor(
            HeapObject::op_new(size_of::<Undefined>(), &raw const witness) as *mut Undefined,
            &raw const witness,
        );
        let witness = AllocationWitness::new(null_value.base, roots, allocation_type::kReadOnly);
        Null::ctor(HeapObject::op_new(size_of::<Null>(), &raw const witness) as *mut Null, &raw const witness);
        let witness = AllocationWitness::new(true_value.base, roots, allocation_type::kReadOnly);
        True::ctor(HeapObject::op_new(size_of::<True>(), &raw const witness) as *mut True, &raw const witness);
        let witness = AllocationWitness::new(false_value.base, roots, allocation_type::kReadOnly);
        False::ctor(HeapObject::op_new(size_of::<False>(), &raw const witness) as *mut False, &raw const witness);
        // The empty string is initialised with an empty hash despite being
        // internalized -- this will be calculated once the hashseed is available.
        // TODO(leszeks): Unify this initialisation with normal string
        // initialisation.
        HeapObject::set_map_after_allocation::<Isolate>(
            empty_string.op_arrow() as *mut HeapObject,
            Self::isolate(this),
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.unchecked_internalized_one_byte_string_map(),
            ),
            SKIP_WRITE_BARRIER,
        );
        SeqOneByteString::clear_padding_destructively(
            internal_Cast_T_SourceLocation_520_d1ea1::<InternalizedString, SeqOneByteString>(
                empty_string,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            0,
        );
        String_::set_length(empty_string.op_arrow() as *mut String_, 0);
        Name::set_raw_hash_field(empty_string.op_arrow() as *mut Name, Name::kEmptyHashField as u32);
        // Partial map allocation
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocatePartialMap(this, instance_types::FIXED_ARRAY_TYPE, kVariableSizeSentinel)
            .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_fixed_array_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocatePartialMap(this, instance_types::TRUSTED_FIXED_ARRAY_TYPE, kVariableSizeSentinel)
            .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_trusted_fixed_array_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocatePartialMap(this, instance_types::PROTECTED_FIXED_ARRAY_TYPE, kVariableSizeSentinel)
            .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_protected_fixed_array_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocatePartialMap(this, instance_types::WEAK_FIXED_ARRAY_TYPE, kVariableSizeSentinel)
            .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_weak_fixed_array_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocatePartialMap(this, instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE, kVariableSizeSentinel)
            .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_weak_homomorphic_fixed_array_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocatePartialMap(this, instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE, kVariableSizeSentinel)
            .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_trusted_weak_fixed_array_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocatePartialMap(this, instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE, kVariableSizeSentinel)
            .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_protected_weak_fixed_array_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocatePartialMap(this, instance_types::WEAK_ARRAY_LIST_TYPE, kVariableSizeSentinel)
            .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_weak_array_list_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocatePartialMap(this, instance_types::FIXED_ARRAY_TYPE, kVariableSizeSentinel)
            .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_fixed_cow_array_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocatePartialMap(this, instance_types::DESCRIPTOR_ARRAY_TYPE, kVariableSizeSentinel)
            .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_descriptor_array_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocatePartialMap(this, instance_types::HOLE_TYPE, kVariableSizeSentinel).To::<Map>(&raw mut map) {
            return false;
        }
        Self::set_hole_map(this, map);
        // Some struct maps which we need for later dependencies
        for entry in rt::each((*kStructTable.p()).begin(), (*kStructTable.p()).end()) {
            if !is_important_struct((*entry).type_) {
                continue;
            }
            let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
            if !Self::AllocatePartialMap(this, (*entry).type_, (*entry).size).To::<Map>(&raw mut map) {
                return false;
            }
            *RootsTable::op_index(Self::roots_table(this), (*entry).index) = map.base.base.ptr();
        }
        let alloc_ = Self::AllocateRaw(
            this,
            TaggedArrayBase_FixedArray_Object::internal_SizeFor_i32_c090c(0),
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.op_arrow(),
            Self::isolate(this),
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(roots.fixed_array_map()),
            SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FixedArray>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *mut FixedArrayBase,
            0,
        );
        Self::set_empty_fixed_array(
            this,
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FixedArray>(
                obj,
                SourceLocation::CurrentIfDebug(),
            ),
        );
        let alloc_ = Self::AllocateRaw(
            this,
            TaggedArrayBase_WeakFixedArray_MaybeObject::internal_SizeFor_i32_c74b6(0),
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.op_arrow(),
            Self::isolate(this),
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.weak_fixed_array_map(),
            ),
            SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WeakFixedArray>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *mut FixedArrayBase,
            0,
        );
        Self::set_empty_weak_fixed_array(
            this,
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WeakFixedArray>(
                obj,
                SourceLocation::CurrentIfDebug(),
            ),
        );
        let allocation = Self::AllocateRaw(
            this,
            WeakArrayList::SizeForCapacity(0),
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !allocation.To_HeapObject(&raw mut obj) {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.op_arrow(),
            Self::isolate(this),
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.weak_array_list_map(),
            ),
            SKIP_WRITE_BARRIER,
        );
        TaggedArrayBase_WeakArrayList_c721::internal_set_capacity_u32_21b2b(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WeakArrayList>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *mut TaggedArrayBase_WeakArrayList_c721,
            0,
        );
        WeakArrayList::set_length(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WeakArrayList>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            0,
        );
        Self::set_empty_weak_array_list(
            this,
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WeakArrayList>(
                obj,
                SourceLocation::CurrentIfDebug(),
            ),
        );
        // Allocate the empty enum cache.
        if !Self::AllocateRaw(
            this,
            size_of::<EnumCache>() as i32,
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        )
        .To_HeapObject(&raw mut obj)
        {
            return false;
        }
        let witness = AllocationWitness::new(obj, roots, allocation_type::kReadOnly);
        let p_5 = HeapObject::op_new(size_of::<EnumCache>(), &raw const witness) as *mut EnumCache;
        EnumCache::ctor(
            p_5,
            &raw const witness,
            internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
                roots.empty_fixed_array(),
            ),
            internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
                roots.empty_fixed_array(),
            ),
        );
        Self::set_empty_enum_cache(this, internal_Tagged_c3d49::<EnumCache, Tagged_HeapObject>::new_T(p_5));
        // Allocate the empty descriptor array.
        let size = DescriptorArray::SizeFor(0);
        if !Self::AllocateRaw(this, size, allocation_type::kReadOnly, allocation_origin::kRuntime, kTaggedAligned)
            .To_HeapObject(&raw mut obj)
        {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.op_arrow(),
            Self::isolate(this),
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.descriptor_array_map(),
            ),
            SKIP_WRITE_BARRIER,
        );
        let array = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<DescriptorArray>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        DescriptorArray::Initialize(
            array.op_arrow(),
            internal_Tagged_c3d49::<EnumCache, Tagged_HeapObject>::internal_new_T_768_ad19d::<EnumCache>(
                roots.empty_enum_cache(),
            ),
            roots.undefined_value().base.base,
            0,
            0,
        );
        DescriptorArray::set_fast_iterable(array.op_arrow(), descriptor_array_fast_iterable_state::kJsonFast);
        Self::set_empty_descriptor_array(
            this,
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<DescriptorArray>(
                obj,
                SourceLocation::CurrentIfDebug(),
            ),
        );
        // Fix the instance_descriptors for the existing maps.
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(roots.meta_map()),
        );
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(roots.fixed_array_map()),
        );
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.trusted_fixed_array_map(),
            ),
        );
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.protected_fixed_array_map(),
            ),
        );
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.weak_fixed_array_map(),
            ),
        );
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.weak_homomorphic_fixed_array_map(),
            ),
        );
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.weak_array_list_map(),
            ),
        );
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.trusted_weak_fixed_array_map(),
            ),
        );
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.protected_weak_fixed_array_map(),
            ),
        );
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.fixed_cow_array_map(),
            ),
        );
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.descriptor_array_map(),
            ),
        );
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(roots.undefined_map()),
        );
        Map::set_is_undetectable(roots.undefined_map().base.op_arrow(), true);
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(roots.null_map()),
        );
        Map::set_is_undetectable(roots.null_map().base.op_arrow(), true);
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(roots.boolean_map()),
        );
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(roots.heap_number_map()),
        );
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(roots.bigint_map()),
        );
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(roots.hole_map()),
        );
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(roots.symbol_map()),
        );
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(roots.free_space_map()),
        );
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.one_pointer_filler_map(),
            ),
        );
        Self::FinalizePartialMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.two_pointer_filler_map(),
            ),
        );
        for entry in rt::each((*kStructTable.p()).begin(), (*kStructTable.p()).end()) {
            if !is_important_struct((*entry).type_) {
                continue;
            }
            Self::FinalizePartialMap(
                this,
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                    roots.object_at((*entry).index),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        for entry in rt::each((*kStringTypeTable.p()).begin(), (*kStringTypeTable.p()).end()) {
            Self::FinalizePartialMap(
                this,
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                    roots.object_at((*entry).index),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        // Map allocation
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::SCOPE_INFO_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_scope_info_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::FIXED_ARRAY_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_module_info_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_closure_feedback_cell_array_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::FEEDBACK_VECTOR_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_feedback_vector_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::FOREIGN_TYPE,
            size_of::<Foreign>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_foreign_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::TRUSTED_FOREIGN_TYPE,
            size_of::<TrustedForeign>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_trusted_foreign_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::HASH_SEED_WRAPPER_TYPE,
            size_of::<HashSeedWrapper>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_hash_seed_wrapper_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::MEGA_DOM_HANDLER_TYPE,
            size_of::<MegaDomHandler>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_mega_dom_handler_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::FIXED_DOUBLE_ARRAY_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_fixed_double_array_map(this, map);
        Map::set_elements_kind(roots.fixed_double_array_map().base.op_arrow(), HOLEY_DOUBLE_ELEMENTS);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::FEEDBACK_METADATA_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_feedback_metadata_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::BYTE_ARRAY_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_byte_array_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::TRUSTED_BYTE_ARRAY_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_trusted_byte_array_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::BYTECODE_ARRAY_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_bytecode_array_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::PROPERTY_ARRAY_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_property_array_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::SMALL_ORDERED_HASH_MAP_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_small_ordered_hash_map_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::SMALL_ORDERED_HASH_SET_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_small_ordered_hash_set_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_small_ordered_name_dictionary_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::INSTRUCTION_STREAM_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_instruction_stream_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::CELL_TYPE,
            size_of::<Cell>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_cell_map(this, map);
        // The invalid_prototype_validity_cell is needed for JSObject maps.
        let alloc_ = Self::AllocateRaw(
            this,
            size_of::<Cell>() as i32,
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        let witness = AllocationWitness::new(obj, roots, allocation_type::kReadOnly);
        let p_6 = HeapObject::op_new(size_of::<Cell>(), &raw const witness) as *mut Cell;
        Cell::ctor_Tagged_ClearedWeakValue(p_6, &raw const witness, Map::kPrototypeChainInvalid);
        Self::set_invalid_prototype_validity_cell(this, internal_Tagged_c3d49::<Cell, Tagged_HeapObject>::new_T(p_6));
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::PROPERTY_CELL_TYPE,
            size_of::<PropertyCell>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_global_property_cell_map(this, map);
        // Allocated early so that its address fits an arm64 compare immediate;
        // optimized code compares context slots against it.
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::CONTEXT_CELL_TYPE,
            size_of::<ContextCell>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_context_cell_map(this, map);
        // The "no closures" and "one closure" FeedbackCell maps need
        // to be marked unstable because their objects can change maps.
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::FEEDBACK_CELL_TYPE,
            size_of::<FeedbackCell>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_no_closures_cell_map(this, map);
        Map::mark_unstable(roots.no_closures_cell_map().base.op_arrow());
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::FEEDBACK_CELL_TYPE,
            size_of::<FeedbackCell>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_one_closure_cell_map(this, map);
        Map::mark_unstable(roots.one_closure_cell_map().base.op_arrow());
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::FEEDBACK_CELL_TYPE,
            size_of::<FeedbackCell>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_many_closures_cell_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::TRANSITION_ARRAY_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_transition_array_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::HASH_TABLE_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_hash_table_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::ORDERED_NAME_DICTIONARY_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_ordered_name_dictionary_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::NAME_DICTIONARY_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_name_dictionary_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::SWISS_NAME_DICTIONARY_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_swiss_name_dictionary_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::GLOBAL_DICTIONARY_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_global_dictionary_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::NUMBER_DICTIONARY_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_number_dictionary_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::REGISTERED_SYMBOL_TABLE_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_registered_symbol_table_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::ARRAY_LIST_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_array_list_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::ACCESSOR_INFO_TYPE,
            AccessorInfo::kSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_accessor_info_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::INTERCEPTOR_INFO_TYPE,
            InterceptorInfo::kSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_interceptor_info_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::PREPARSE_DATA_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_preparse_data_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::SHARED_FUNCTION_INFO_TYPE,
            SharedFunctionInfo::kSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_shared_function_info_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::CODE_TYPE,
            Code::kSize as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_code_map(this, map);
        true
    }

    pub unsafe fn CreateLateReadOnlyNonJSReceiverMaps(this: *mut Self) -> bool {
        // Setup the struct maps.
        for entry in rt::each((*kStructTable.p()).begin(), (*kStructTable.p()).end()) {
            if is_important_struct((*entry).type_) {
                continue;
            }
            let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
            if !Self::AllocateMap(
                this,
                allocation_type::kReadOnly,
                (*entry).type_,
                (*entry).size,
                TERMINAL_FAST_ELEMENTS_KIND,
                0,
            )
            .To::<Map>(&raw mut map)
            {
                return false;
            }
            *RootsTable::op_index(Self::roots_table(this), (*entry).index) = map.base.base.ptr();
        }
        // The DescriptorArray map is pre-allocated and initialized above.
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE,
            size_of::<HeapNumber>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_uninitialized_heap_number_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turboshaft_word32set_type_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turboshaft_word64set_type_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turboshaft_float64set_type_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE,
            OnHeapBasicBlockProfilerData::SizeFor(),
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_on_heap_basic_block_profiler_data_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::TURBOFAN_BITSET_TYPE_TYPE,
            TurbofanBitsetType::SizeFor(),
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turbofan_bitset_type_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::TURBOFAN_UNION_TYPE_TYPE,
            TurbofanUnionType::SizeFor(),
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turbofan_union_type_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::TURBOFAN_RANGE_TYPE_TYPE,
            TurbofanRangeType::SizeFor(),
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turbofan_range_type_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE,
            TurbofanHeapConstantType::SizeFor(),
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turbofan_heap_constant_type_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE,
            TurbofanOtherNumberConstantType::SizeFor(),
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turbofan_other_number_constant_type_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE,
            TurboshaftWord32RangeType::SizeFor(),
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turboshaft_word32range_type_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE,
            TurboshaftWord64RangeType::SizeFor(),
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turboshaft_word64range_type_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE,
            TurboshaftFloat64RangeType::SizeFor(),
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_turboshaft_float64range_type_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::SORT_STATE_TYPE,
            SortState::SizeFor(),
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_sort_state_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::WASM_FAST_API_CALL_DATA_TYPE,
            WasmFastApiCallData::SizeFor(),
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_fast_api_call_data_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::WASM_STRING_VIEW_ITER_TYPE,
            WasmStringViewIter::SizeFor(),
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_string_view_iter_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::ORDERED_HASH_MAP_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_ordered_hash_map_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::ORDERED_HASH_SET_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_ordered_hash_set_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_simple_number_dictionary_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::SIMPLE_NAME_DICTIONARY_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_simple_name_dictionary_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_name_to_index_hash_table_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::DOUBLE_STRING_CACHE_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_double_string_cache_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::EMBEDDER_DATA_ARRAY_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_embedder_data_array_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::EPHEMERON_HASH_TABLE_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_ephemeron_hash_table_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::SCRIPT_CONTEXT_TABLE_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_script_context_table_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_sloppy_arguments_elements_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_object_boilerplate_description_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::COVERAGE_INFO_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_coverage_info_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::REG_EXP_MATCH_INFO_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_regexp_match_info_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::REG_EXP_DATA_TYPE,
            size_of::<RegExpData>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_regexp_data_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::ATOM_REG_EXP_DATA_TYPE,
            size_of::<AtomRegExpData>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_atom_regexp_data_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::IR_REG_EXP_DATA_TYPE,
            size_of::<IrRegExpData>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_ir_regexp_data_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::SOURCE_TEXT_MODULE_TYPE,
            size_of::<SourceTextModule>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_source_text_module_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::SYNTHETIC_MODULE_TYPE,
            size_of::<SyntheticModule>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_synthetic_module_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::WASM_IMPORT_DATA_TYPE,
            WasmImportData::kSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_import_data_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::WASM_CAPI_FUNCTION_DATA_TYPE,
            WasmCapiFunctionData::kSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_capi_function_data_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE,
            WasmExportedFunctionData::kSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_exported_function_data_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::WASM_INTERNAL_FUNCTION_TYPE,
            WasmInternalFunction::kSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_internal_function_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::WASM_FUNC_REF_TYPE,
            WasmFuncRef::kSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_func_ref_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::WASM_RESUME_DATA_TYPE,
            WasmResumeData::kSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_resume_data_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::WASM_SUSPENDER_OBJECT_TYPE,
            WasmSuspenderObject::kSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_suspender_object_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::WASM_CONTINUATION_OBJECT_TYPE,
            WasmContinuationObject::kSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_continuation_object_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::WASM_STACK_OBJECT_TYPE,
            WasmStackObject::kSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_stack_object_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::WASM_TYPE_INFO_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_type_info_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::WASM_NULL_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_null_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE,
            WasmTrustedInstanceData::kSize as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_trusted_instance_data_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::WASM_DISPATCH_TABLE_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_dispatch_table_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_wasm_dispatch_table_for_imports_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::WEAK_CELL_TYPE,
            size_of::<WeakCell>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_weak_cell_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::DICTIONARY_TEMPLATE_INFO_TYPE,
            size_of::<DictionaryTemplateInfo>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_dictionary_template_info_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::FUNCTION_TEMPLATE_INFO_TYPE,
            size_of::<FunctionTemplateInfo>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_function_template_info_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::OBJECT_TEMPLATE_INFO_TYPE,
            size_of::<ObjectTemplateInfo>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_object_template_info_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::INTERPRETER_DATA_TYPE,
            size_of::<InterpreterData>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_interpreter_data_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::DEBUG_INFO_TYPE,
            size_of::<DebugInfo>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_debug_info_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE,
            size_of::<UncompiledDataWithoutPreparseData>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_uncompiled_data_without_preparse_data_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE,
            size_of::<UncompiledDataWithPreparseData>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_uncompiled_data_with_preparse_data_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE,
            size_of::<UncompiledDataWithoutPreparseDataWithJob>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_uncompiled_data_without_preparse_data_with_job_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE,
            size_of::<UncompiledDataWithPreparseDataAndJob>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_uncompiled_data_with_preparse_data_and_job_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE,
            SharedFunctionInfoWrapper::kSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_shared_function_info_wrapper_map(this, map);
        true
    }

    pub unsafe fn CreateLateReadOnlyJSReceiverMaps(this: *mut Self) -> bool {
        let _late_jsreceiver_maps_handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let roots = ReadOnlyRoots::new(this);
        // JSMessageObject and JSExternalObject types are wrappers around a set
        // of primitive values and exist only for the purpose of passing the data
        // across V8 Api. They are not supposed to be leaked to user JS code
        // except from d8 tests and they are not proper JSReceivers.
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::JS_MESSAGE_OBJECT_TYPE,
            size_of::<JSMessageObject>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_message_object_map(this, map);
        Map::SetEnumLength(roots.message_object_map().base.op_arrow(), 0);
        Map::set_is_extensible(roots.message_object_map().base.op_arrow(), false);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::JS_EXTERNAL_OBJECT_TYPE,
            size_of::<JSExternalObject>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_external_map(this, map);
        Map::SetEnumLength(roots.external_map().base.op_arrow(), 0);
        Map::set_is_extensible(roots.external_map().base.op_arrow(), false);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE,
            CppHeapExternalObject::kHeaderSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_cpp_heap_external_map(this, map);
        let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if !Self::AllocateMap(
            this,
            allocation_type::kReadOnly,
            instance_types::CPP_GCMANAGED_BASE_TYPE,
            CppGCManagedBase::kHeaderSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
        )
        .To::<Map>(&raw mut map)
        {
            return false;
        }
        Self::set_cpp_gc_managed_base_map(this, map);
        true
    }

    /// For static-roots builds, pads the object to the required size.
    /// For static roots we need the r/o space to have identical layout on all
    /// compile targets. Varying objects are padded to their biggest size.
    pub unsafe fn StaticRootsEnsureAllocatedSize(this: *mut Self, obj: DirectHandle<HeapObject>, required: i32) {
        let obj_size = HeapObject::Size(obj.op_arrow().internal_op_arrow_const_3ce6b().op_arrow());
        if required == obj_size {
            return;
        }
        let _cmp = CmpLTImpl_i32_i32(obj_size, required);
        rt::check!(_cmp, V8_Fatal, c"obj_size < required");
        let filler_size = required.wrapping_sub(obj_size);
        let filler = HeapAllocator::AllocateRawWith::<1>(
            Self::allocator(this),
            filler_size,
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        Self::CreateFillerObjectAt(
            this,
            filler.address(),
            filler_size,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(true),
            __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
        );
        let _cmp = CmpEQImpl_usize_usize(
            filler.address(),
            HeapObject::address(obj.op_arrow().internal_op_arrow_const_3ce6b().op_arrow())
                .wrapping_add(obj_size as usize),
        );
        rt::check!(_cmp, V8_Fatal, c"filler.address() == obj->address() + obj_size");
        let _cmp = CmpEQImpl_usize_usize(
            filler.address().wrapping_add(HeapObject::Size(filler.op_arrow()) as usize),
            HeapObject::address(obj.op_arrow().internal_op_arrow_const_3ce6b().op_arrow())
                .wrapping_add(required as usize),
        );
        rt::check!(_cmp, V8_Fatal, c"filler.address() + filler->Size() == obj->address() + required");
    }

    pub unsafe fn CreateImportantReadOnlyObjects(this: *mut Self) -> bool {
        // Allocate some objects early to get addresses to fit as arm64 immediates.
        let mut obj = Tagged_HeapObject::new();
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        let _initial_objects_handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        // Hash seed for strings

        let factory = Isolate::factory(Self::isolate(this));
        Self::set_hash_seed(this, Factory::NewHashSeedWrapper(factory).internal_op_deref_const_a21ff());
        HashSeed::InitializeRoots(Self::isolate(this));
        // Important strings and symbols
        for entry in rt::each((*kImportantConstantStringTable.p()).begin(), (*kImportantConstantStringTable.p()).end())
        {
            if (*entry).index == root_index::kempty_string {
                // Special case the empty string, since it's allocated and initialised in
                // the initial section.
                StringTable::InsertEmptyStringForBootstrapping(
                    Isolate::string_table(Self::isolate(this)),
                    Self::isolate(this),
                );
            } else {
                let str_ = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_InternalizeString_Vector_const_u8_27337(
                        factory as *mut FactoryBase<Factory>,
                        OneByteVector_usize((*entry).contents.data(), (*entry).contents.size()),
                    ),
                );
                *RootsTable::op_index(Self::roots_table(this), (*entry).index) =
                    HeapObject::ptr(str_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            }
        }
        // not used
        let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
            Isolate::factory(Self::isolate(this)),
            allocation_type::kReadOnly,
        ));
        *RootsTable::op_index(Self::roots_table(this), root_index::knot_mapped_symbol) =
            HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
            Isolate::factory(Self::isolate(this)),
            allocation_type::kReadOnly,
        ));
        *RootsTable::op_index(Self::roots_table(this), root_index::kuninitialized_symbol) =
            HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
            Isolate::factory(Self::isolate(this)),
            allocation_type::kReadOnly,
        ));
        *RootsTable::op_index(Self::roots_table(this), root_index::kmegamorphic_symbol) =
            HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
            Isolate::factory(Self::isolate(this)),
            allocation_type::kReadOnly,
        ));
        *RootsTable::op_index(Self::roots_table(this), root_index::kelements_transition_symbol) =
            HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
            Isolate::factory(Self::isolate(this)),
            allocation_type::kReadOnly,
        ));
        *RootsTable::op_index(Self::roots_table(this), root_index::kmega_dom_symbol) =
            HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        // SYMBOL_INIT used again later.
        // Empty elements
        let empty_property_dictionary =
            DirectHandle::<NameDictionary>::internal_new_T_674_f08ef(NameDictionary::New_Isolate(
                Self::isolate(this),
                1,
                allocation_type::kReadOnly,
                USE_CUSTOM_MINIMUM_CAPACITY,
            ));
        Self::set_empty_property_dictionary(this, empty_property_dictionary.internal_op_deref_const_6bcd5());
        // Allocate the empty OrderedNameDictionary
        let empty_ordered_property_dictionary = DirectHandle::<OrderedNameDictionary>::internal_new_T_674_f08ef(
            OrderedNameDictionary::AllocateEmpty(Self::isolate(this), allocation_type::kReadOnly).ToHandleChecked(),
        );
        Self::set_empty_ordered_property_dictionary(
            this,
            empty_ordered_property_dictionary.internal_op_deref_const_6bcd5(),
        );
        if !Self::AllocateRaw(
            this,
            PrimitiveArrayBase_ByteArray_u8::internal_SizeFor_i32_899b3(0),
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        )
        .To_HeapObject(&raw mut obj)
        {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.op_arrow(),
            Self::isolate(this),
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(roots.byte_array_map()),
            SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ByteArray>(obj, SourceLocation::CurrentIfDebug())
                .op_arrow() as *mut FixedArrayBase,
            0,
        );
        Self::set_empty_byte_array(
            this,
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ByteArray>(
                obj,
                SourceLocation::CurrentIfDebug(),
            ),
        );
        let alloc_ = Self::AllocateRaw(
            this,
            ScopeInfo::SizeFor(0),
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.op_arrow(),
            Self::isolate(this),
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(roots.scope_info_map()),
            SKIP_WRITE_BARRIER,
        );
        let flags: i32 = 0;
        ScopeInfo::set_flags(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ScopeInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            ScopeInfo_Flags::new_u32(flags as u32),
            kRelaxedStore,
        );
        ScopeInfo::set_context_local_count(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ScopeInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            0,
        );
        ScopeInfo::set_parameter_count(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ScopeInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            0,
        );
        ScopeInfo::set_position_info_start(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ScopeInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            0,
        );
        ScopeInfo::set_position_info_end(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ScopeInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            0,
        );
        Self::set_empty_scope_info(
            this,
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ScopeInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            ),
        );
        if !Self::AllocateRaw(
            this,
            TaggedArrayBase_FixedArray_Object::internal_SizeFor_i32_c090c(0),
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        )
        .To_HeapObject(&raw mut obj)
        {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.op_arrow(),
            Self::isolate(this),
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.property_array_map(),
            ),
            SKIP_WRITE_BARRIER,
        );
        PropertyArray::initialize_length(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<PropertyArray>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            0,
        );
        Self::set_empty_property_array(
            this,
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<PropertyArray>(
                obj,
                SourceLocation::CurrentIfDebug(),
            ),
        );
        // Compared against by optimized code, like the context cell map.
        Self::set_undefined_context_cell(
            this,
            Factory::NewContextCell(
                factory,
                DirectHandle::<JSAny>::internal_new_T_674_84c5b::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
                ),
                allocation_type::kReadOnly,
            )
            .internal_op_deref_const_6bcd5(),
        );
        // Heap Numbers
        // The -0 value must be set before NewNumber works.
        Self::set_minus_zero_value(
            this,
            FactoryBase::<Factory>::NewHeapNumber::<4>(factory as *mut FactoryBase<Factory>, -0.0)
                .internal_op_deref_const_a21ff(),
        );
        Self::set_nan_value(
            this,
            FactoryBase::<Factory>::NewHeapNumber::<4>(factory as *mut FactoryBase<Factory>, f64::NAN)
                .internal_op_deref_const_a21ff(),
        );
        Self::set_undefined_nan_value(
            this,
            FactoryBase::<Factory>::NewHeapNumberFromBits::<4>(
                factory as *mut FactoryBase<Factory>,
                kUndefinedNanInt64,
            )
            .internal_op_deref_const_a21ff(),
        );
        Self::set_hole_nan_value(
            this,
            FactoryBase::<Factory>::NewHeapNumberFromBits::<4>(factory as *mut FactoryBase<Factory>, kHoleNanInt64)
                .internal_op_deref_const_a21ff(),
        );
        Self::set_infinity_value(
            this,
            FactoryBase::<Factory>::NewHeapNumber::<4>(factory as *mut FactoryBase<Factory>, f64::INFINITY)
                .internal_op_deref_const_a21ff(),
        );
        Self::set_minus_infinity_value(
            this,
            FactoryBase::<Factory>::NewHeapNumber::<4>(factory as *mut FactoryBase<Factory>, -f64::INFINITY)
                .internal_op_deref_const_a21ff(),
        );
        true
    }

    pub unsafe fn CreateReadOnlyObjects(this: *mut Self) -> bool {
        let _initial_objects_handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let factory = Isolate::factory(Self::isolate(this));
        let roots = ReadOnlyRoots::new(this);
        let mut obj = Tagged_HeapObject::new();
        // Heap Numbers that generated code never compares against, so their
        // addresses need not fit an arm64 immediate.
        Self::set_max_safe_integer(
            this,
            FactoryBase::<Factory>::NewHeapNumber::<4>(factory as *mut FactoryBase<Factory>, kMaxSafeInteger)
                .internal_op_deref_const_a21ff(),
        );
        Self::set_max_uint_32(
            this,
            FactoryBase::<Factory>::NewHeapNumber::<4>(factory as *mut FactoryBase<Factory>, kMaxUInt32 as f64)
                .internal_op_deref_const_a21ff(),
        );
        Self::set_smi_min_value(
            this,
            FactoryBase::<Factory>::NewHeapNumber::<4>(factory as *mut FactoryBase<Factory>, kSmiMinValue as f64)
                .internal_op_deref_const_a21ff(),
        );
        Self::set_smi_max_value_plus_one(
            this,
            FactoryBase::<Factory>::NewHeapNumber::<4>(factory as *mut FactoryBase<Factory>, 0.0 - kSmiMinValue as f64)
                .internal_op_deref_const_a21ff(),
        );
        let alloc_ = Self::AllocateRaw(
            this,
            TaggedArrayBase_ArrayList_Object_HeapObject::internal_SizeFor_i32_49a29(0),
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.op_arrow(),
            Self::isolate(this),
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(roots.array_list_map()),
            SKIP_WRITE_BARRIER,
        );
        // Unchecked to skip failing checks since required roots are uninitialized.
        TaggedArrayBase_ArrayList_Object_HeapObject::internal_set_capacity_u32_23924(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ArrayList>(obj).op_arrow()
                as *mut TaggedArrayBase_ArrayList_Object_HeapObject,
            0,
        );
        ArrayList::set_length(internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ArrayList>(obj).op_arrow(), 0);
        Self::set_empty_array_list(this, internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ArrayList>(obj));
        let alloc_ = Self::AllocateRaw(
            this,
            TaggedArrayBase_bc34::internal_SizeFor_i32_03145(0),
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.op_arrow(),
            Self::isolate(this),
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.object_boilerplate_description_map(),
            ),
            SKIP_WRITE_BARRIER,
        );
        TaggedArrayBase_bc34::internal_set_capacity_u32_9c894(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ObjectBoilerplateDescription>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *mut TaggedArrayBase_bc34,
            0,
        );
        ObjectBoilerplateDescription::set_backing_store_size(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ObjectBoilerplateDescription>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            0,
        );
        ObjectBoilerplateDescription::set_flags(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ObjectBoilerplateDescription>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            0,
        );
        Self::set_empty_object_boilerplate_description(
            this,
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ObjectBoilerplateDescription>(
                obj,
                SourceLocation::CurrentIfDebug(),
            ),
        );
        // Empty array boilerplate description
        let alloc_ = Self::AllocateRaw(
            this,
            size_of::<ArrayBoilerplateDescription>() as i32,
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        );
        if !alloc_.To_HeapObject(&raw mut obj) {
            return false;
        }
        let witness = AllocationWitness::new(obj, roots, allocation_type::kReadOnly);
        let p_1 = HeapObject::op_new(size_of::<ArrayBoilerplateDescription>(), &raw const witness)
            as *mut ArrayBoilerplateDescription;
        ArrayBoilerplateDescription::ctor(
            p_1,
            &raw const witness,
            PACKED_SMI_ELEMENTS,
            internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
                roots.empty_fixed_array(),
            ),
        );
        Self::set_empty_array_boilerplate_description(
            this,
            internal_Tagged_c3d49::<ArrayBoilerplateDescription, Tagged_HeapObject>::new_T(p_1),
        );
        // Empty arrays.
        if !Self::AllocateRaw(
            this,
            TaggedArrayBase_ebc1::internal_SizeFor_i32_372f8(0),
            allocation_type::kReadOnly,
            allocation_origin::kRuntime,
            kTaggedAligned,
        )
        .To_HeapObject(&raw mut obj)
        {
            return false;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.op_arrow(),
            Self::isolate(this),
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.closure_feedback_cell_array_map(),
            ),
            SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ClosureFeedbackCellArray>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *mut FixedArrayBase,
            0,
        );
        Self::set_empty_closure_feedback_cell_array(
            this,
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ClosureFeedbackCellArray>(
                obj,
                SourceLocation::CurrentIfDebug(),
            ),
        );
        // Allocate the empty SwissNameDictionary
        let empty_swiss_property_dictionary = Factory::CreateCanonicalEmptySwissNameDictionary(factory);
        Self::set_empty_swiss_property_dictionary(
            this,
            empty_swiss_property_dictionary.internal_op_deref_const_6bcd5(),
        );
        Self::StaticRootsEnsureAllocatedSize(
            this,
            DirectHandle::<HeapObject>::new_T_669::<SwissNameDictionary>(empty_swiss_property_dictionary),
            8 * kTaggedSize,
        );
        Map::SetConstructorFunctionIndex(roots.bigint_map().base.op_arrow(), Context::BIGINT_FUNCTION_INDEX as i32);
        for entry in
            rt::each((*kNotImportantConstantStringTable.p()).begin(), (*kNotImportantConstantStringTable.p()).end())
        {
            let str_ = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_InternalizeString_Vector_const_u8_27337(
                    factory as *mut FactoryBase<Factory>,
                    OneByteVector_usize((*entry).contents.data(), (*entry).contents.size()),
                ),
            );
            *RootsTable::op_index(Self::roots_table(this), (*entry).index) =
                HeapObject::ptr(str_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        }
        // Finish initializing oddballs after creating the string table.
        Oddball::FinishInitialization(
            roots.undefined_value().base.op_arrow() as *mut Oddball,
            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.undefined_string(),
            ),
            Tagged_Number::internal_new_T_674_d916f::<HeapNumber>(roots.undefined_nan_value()),
            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.undefined_string(),
            ),
        );
        Oddball::FinishInitialization(
            roots.null_value().base.op_arrow() as *mut Oddball,
            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.null_string(),
            ),
            Tagged_Number::internal_new_Tagged_Smi_674_36c61(Smi::zero()),
            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.object_string(),
            ),
        );
        Oddball::FinishInitialization(
            roots.true_value().base.op_arrow() as *mut Oddball,
            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.true_string(),
            ),
            Tagged_Number::internal_new_Tagged_Smi_674_36c61(Smi::FromInt(1)),
            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.boolean_string(),
            ),
        );
        Oddball::FinishInitialization(
            roots.false_value().base.op_arrow() as *mut Oddball,
            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.false_string(),
            ),
            Tagged_Number::internal_new_Tagged_Smi_674_36c61(Smi::zero()),
            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.boolean_string(),
            ),
        );
        {
            let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
            // not used
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::karray_buffer_wasm_memory_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kcall_site_info_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kclass_fields_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kclass_positions_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kdetached_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kerror_end_pos_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kerror_message_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kerror_script_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kerror_stack_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kerror_start_pos_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kfrozen_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kinterpreter_trampoline_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::knative_context_index_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::knonextensible_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kpromise_debug_message_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kpromise_forwarding_handler_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kpromise_handled_by_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kpromise_awaited_by_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kregexp_result_regexp_input_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kregexp_result_regexp_last_index_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::ksealed_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::ktemplate_literal_function_literal_id_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::ktemplate_literal_slot_id_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kwasm_cross_instance_call_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kwasm_exception_tag_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kwasm_exception_values_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kwasm_uncatchable_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kwasm_debug_proxy_cache_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
                Isolate::factory(Self::isolate(this)),
                allocation_type::kReadOnly,
            ));
            *RootsTable::op_index(Self::roots_table(this), root_index::kwasm_debug_proxy_names_symbol) =
                HeapObject::ptr(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        }
        {
            let _handle_scope_2 = rt::scoped(HandleScope::new(Self::isolate(this)));
            // not used
            let async_iterator_symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(
                factory,
                allocation_type::kReadOnly,
            ));
            let async_iterator_symbold =
                DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                    factory,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Symbol.asyncIterator".as_ptr(),
                        __size_: 20,
                        _of: std::marker::PhantomData,
                    },
                ));
            Symbol::set_description(
                async_iterator_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                    async_iterator_symbold.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            *RootsTable::op_index(Self::roots_table(this), root_index::kasync_iterator_symbol) = HeapObject::ptr(
                async_iterator_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
            );
            let intl_fallback_symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(
                factory,
                allocation_type::kReadOnly,
            ));
            let intl_fallback_symbold =
                DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                    factory,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"IntlLegacyConstructedSymbol".as_ptr(),
                        __size_: 27,
                        _of: std::marker::PhantomData,
                    },
                ));
            Symbol::set_description(
                intl_fallback_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                    intl_fallback_symbold.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            *RootsTable::op_index(Self::roots_table(this), root_index::kintl_fallback_symbol) = HeapObject::ptr(
                intl_fallback_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
            );
            let match_symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(
                factory,
                allocation_type::kReadOnly,
            ));
            let match_symbold = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Symbol.match".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
            ));
            Symbol::set_description(
                match_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                    match_symbold.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            *RootsTable::op_index(Self::roots_table(this), root_index::kmatch_symbol) = HeapObject::ptr(
                match_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
            );
            let search_symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(
                factory,
                allocation_type::kReadOnly,
            ));
            let search_symbold = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Symbol.search".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
            ));
            Symbol::set_description(
                search_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                    search_symbold.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            *RootsTable::op_index(Self::roots_table(this), root_index::ksearch_symbol) = HeapObject::ptr(
                search_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
            );
            let unscopables_symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(
                factory,
                allocation_type::kReadOnly,
            ));
            let unscopables_symbold =
                DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                    factory,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Symbol.unscopables".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    },
                ));
            Symbol::set_description(
                unscopables_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                    unscopables_symbold.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            *RootsTable::op_index(Self::roots_table(this), root_index::kunscopables_symbol) = HeapObject::ptr(
                unscopables_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
            );
            let dispose_symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(
                factory,
                allocation_type::kReadOnly,
            ));
            let dispose_symbold = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Symbol.dispose".as_ptr(),
                    __size_: 14,
                    _of: std::marker::PhantomData,
                },
            ));
            Symbol::set_description(
                dispose_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                    dispose_symbold.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            *RootsTable::op_index(Self::roots_table(this), root_index::kdispose_symbol) = HeapObject::ptr(
                dispose_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
            );
            let async_dispose_symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(
                factory,
                allocation_type::kReadOnly,
            ));
            let async_dispose_symbold =
                DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                    factory,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Symbol.asyncDispose".as_ptr(),
                        __size_: 19,
                        _of: std::marker::PhantomData,
                    },
                ));
            Symbol::set_description(
                async_dispose_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                    async_dispose_symbold.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            *RootsTable::op_index(Self::roots_table(this), root_index::kasync_dispose_symbol) = HeapObject::ptr(
                async_dispose_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
            );
            // not used
            let has_instance_symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(
                factory,
                allocation_type::kReadOnly,
            ));
            let has_instance_symbold =
                DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                    factory,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Symbol.hasInstance".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    },
                ));
            Symbol::set_is_well_known_symbol(
                has_instance_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                true,
            );
            Symbol::set_description(
                has_instance_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                    has_instance_symbold.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            *RootsTable::op_index(Self::roots_table(this), root_index::khas_instance_symbol) = HeapObject::ptr(
                has_instance_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
            );
            let to_string_tag_symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(
                factory,
                allocation_type::kReadOnly,
            ));
            let to_string_tag_symbold =
                DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                    factory,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Symbol.toStringTag".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    },
                ));
            Symbol::set_is_well_known_symbol(
                to_string_tag_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                true,
            );
            Symbol::set_description(
                to_string_tag_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                    to_string_tag_symbold.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            *RootsTable::op_index(Self::roots_table(this), root_index::kto_string_tag_symbol) = HeapObject::ptr(
                to_string_tag_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
            );
            // Mark "Interesting Symbols" appropriately.
            Symbol::set_is_interesting_symbol(
                to_string_tag_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                true,
            );
        }
        // not used
        Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Symbol.iterator".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
        );
        Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Symbol.matchAll".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
        );
        Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Symbol.replace".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
        );
        Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Symbol.species".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
        );
        Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Symbol.split".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
        );
        // not used
        Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Symbol.toPrimitive".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
        );
        // not used
        Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Symbol.isConcatSpreadable".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
        );
        // not used
        let constructor_string = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"constructor".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
        ));
        *RootsTable::op_index(Self::roots_table(this), root_index::kconstructor_string) = HeapObject::ptr(
            constructor_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
        );
        let next_string = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"next".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        ));
        *RootsTable::op_index(Self::roots_table(this), root_index::knext_string) =
            HeapObject::ptr(next_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        let resolve_string = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"resolve".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ));
        *RootsTable::op_index(Self::roots_table(this), root_index::kresolve_string) =
            HeapObject::ptr(resolve_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        let then_string = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"then".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        ));
        *RootsTable::op_index(Self::roots_table(this), root_index::kthen_string) =
            HeapObject::ptr(then_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        let valueOf_string = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"valueOf".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ));
        *RootsTable::op_index(Self::roots_table(this), root_index::kvalueOf_string) =
            HeapObject::ptr(valueOf_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        // not used
        let iterator_symbol =
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kReadOnly));
        let iterator_symbold = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Symbol.iterator".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
        ));
        Symbol::set_description(
            iterator_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                iterator_symbold.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        *RootsTable::op_index(Self::roots_table(this), root_index::kiterator_symbol) =
            HeapObject::ptr(iterator_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        let match_all_symbol =
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kReadOnly));
        let match_all_symbold = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Symbol.matchAll".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
        ));
        Symbol::set_description(
            match_all_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                match_all_symbold.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        *RootsTable::op_index(Self::roots_table(this), root_index::kmatch_all_symbol) = HeapObject::ptr(
            match_all_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
        );
        let replace_symbol =
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kReadOnly));
        let replace_symbold = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Symbol.replace".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
        ));
        Symbol::set_description(
            replace_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                replace_symbold.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        *RootsTable::op_index(Self::roots_table(this), root_index::kreplace_symbol) =
            HeapObject::ptr(replace_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        let species_symbol =
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kReadOnly));
        let species_symbold = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Symbol.species".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
        ));
        Symbol::set_description(
            species_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                species_symbold.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        *RootsTable::op_index(Self::roots_table(this), root_index::kspecies_symbol) =
            HeapObject::ptr(species_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        let split_symbol =
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kReadOnly));
        let split_symbold = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Symbol.split".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
        ));
        Symbol::set_description(
            split_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                split_symbold.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        *RootsTable::op_index(Self::roots_table(this), root_index::ksplit_symbol) =
            HeapObject::ptr(split_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        // not used
        let to_primitive_symbol =
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kReadOnly));
        let to_primitive_symbold = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Symbol.toPrimitive".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
        ));
        Symbol::set_description(
            to_primitive_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                to_primitive_symbold.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        *RootsTable::op_index(Self::roots_table(this), root_index::kto_primitive_symbol) = HeapObject::ptr(
            to_primitive_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
        );
        // not used
        let is_concat_spreadable_symbol =
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kReadOnly));
        let is_concat_spreadable_symbold =
            DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Symbol.isConcatSpreadable".as_ptr(),
                    __size_: 25,
                    _of: std::marker::PhantomData,
                },
            ));
        Symbol::set_is_well_known_symbol(
            is_concat_spreadable_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            true,
        );
        Symbol::set_description(
            is_concat_spreadable_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                is_concat_spreadable_symbold.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        *RootsTable::op_index(Self::roots_table(this), root_index::kis_concat_spreadable_symbol) = HeapObject::ptr(
            is_concat_spreadable_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
        );
        // Mark "Interesting Symbols" appropriately.
        Symbol::set_is_interesting_symbol(
            to_primitive_symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            true,
        );
        ReadOnlyRoots::VerifyNameForProtectorsPages(&raw const roots);
        let slow_element_dictionary = DirectHandle::<NumberDictionary>::internal_new_T_674_f08ef(HashTable::<NumberDictionary, NumberDictionaryShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__9ffc1(Self::isolate(this), 1, allocation_type::kReadOnly, USE_CUSTOM_MINIMUM_CAPACITY));
        Self::set_empty_slow_element_dictionary(this, slow_element_dictionary.internal_op_deref_const_6bcd5());
        let empty_symbol_table = DirectHandle::<RegisteredSymbolTable>::internal_new_T_674_f08ef(HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__dbdf4(Self::isolate(this), 1, allocation_type::kReadOnly, USE_CUSTOM_MINIMUM_CAPACITY));
        Self::set_empty_symbol_table(this, empty_symbol_table.internal_op_deref_const_6bcd5());
        // Allocate the empty OrderedHashMap.
        let empty_ordered_hash_map = DirectHandle::<OrderedHashMap>::internal_new_T_674_f08ef(
            OrderedHashMap::AllocateEmpty(Self::isolate(this), allocation_type::kReadOnly).ToHandleChecked(),
        );
        Self::set_empty_ordered_hash_map(this, empty_ordered_hash_map.internal_op_deref_const_6bcd5());
        // Allocate the empty OrderedHashSet.
        let empty_ordered_hash_set = DirectHandle::<OrderedHashSet>::internal_new_T_674_f08ef(
            OrderedHashSet::AllocateEmpty(Self::isolate(this), allocation_type::kReadOnly).ToHandleChecked(),
        );
        Self::set_empty_ordered_hash_set(this, empty_ordered_hash_set.internal_op_deref_const_6bcd5());
        // Allocate the empty FeedbackMetadata.
        let empty_feedback_metadata = DirectHandle::<FeedbackMetadata>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFeedbackMetadata_i32_i32_AllocationType_a947a(
                factory as *mut FactoryBase<Factory>,
                0,
                0,
                allocation_type::kReadOnly,
            ),
        );
        Self::set_empty_feedback_metadata(this, empty_feedback_metadata.internal_op_deref_const_6bcd5());
        // Canonical scope arrays.
        let global_this_binding = ScopeInfo::CreateGlobalThisBinding(Self::isolate(this));
        Self::set_global_this_binding_scope_info(this, global_this_binding.internal_op_deref_const_6bcd5());
        let empty_function = ScopeInfo::CreateForEmptyFunction(Self::isolate(this));
        Self::set_empty_function_scope_info(this, empty_function.internal_op_deref_const_6bcd5());
        let native_scope_info = ScopeInfo::CreateForNativeContext(Self::isolate(this));
        Self::set_native_scope_info(this, native_scope_info.internal_op_deref_const_6bcd5());
        let shadow_realm_scope_info = ScopeInfo::CreateForShadowRealmNativeContext(Self::isolate(this));
        Self::set_shadow_realm_scope_info(this, shadow_realm_scope_info.internal_op_deref_const_6bcd5());
        // Allocate FeedbackCell for builtins.
        let many_closures_cell = Factory::NewManyClosuresCell(factory, allocation_type::kReadOnly);
        Self::set_many_closures_cell(this, many_closures_cell.internal_op_deref_const_6bcd5());
        // Allocate and initialize table for preallocated number strings.
        {
            let _handle_scope_3 = rt::scoped(HandleScope::new(Self::isolate(this)));
            let preallocated_number_string_table =
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    factory as *mut FactoryBase<Factory>,
                    kPreallocatedNumberStringTableSize,
                    allocation_type::kReadOnly,
                    AllocationHint::new(),
                );
            rt::local!(arr, [i8; 16]);
            let buffer = base_Vector_02473::<i8>::new_T_usize(arr as *mut i8, rt::len(arr));
            for i in 0..10i32 {
                let root_index = RootsTable::SingleCharacterStringIndex((b'0' as i32).wrapping_add(i));
                let str_ = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    Factory::read_only_roots(factory).object_at(root_index),
                    SourceLocation::CurrentIfDebug(),
                );
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    preallocated_number_string_table.internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    i as u32,
                    Tagged_Object::new_TaggedImpl_1_usize(str_.base.base),
                    kDefaultMode,
                );
            }
            // This code duplicates FactoryBase::SmiToNumber.
            for i in 10..kPreallocatedNumberStringTableSize {
                let string = IntToStringView(i as i32, buffer);
                let str_ = Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_InternalizeString_string_view_d7074(
                        factory as *mut FactoryBase<Factory>,
                        string,
                    ),
                );
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    preallocated_number_string_table.internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    i,
                    Tagged_Object::new_TaggedImpl_1_usize(str_.internal_op_deref_const_a21ff().base.base),
                    kDefaultMode,
                );
            }
            Self::set_preallocated_number_string_table(
                this,
                preallocated_number_string_table.internal_op_deref_const_a21ff(),
            );
        }
        let make_hole = Heap_CreateReadOnlyObjects_Lambda { this_: this, roots, factory };
        // Set up the hole values in one range
        Self::set_the_hole_value(
            this,
            internal_UncheckedCast_T_244_a746d::<Hole, TheHole>(Heap_CreateReadOnlyObjects_Lambda::call(
                &raw const make_hole,
            )),
        );
        Self::set_property_cell_hole_value(
            this,
            internal_UncheckedCast_T_244_a746d::<Hole, PropertyCellHole>(Heap_CreateReadOnlyObjects_Lambda::call(
                &raw const make_hole,
            )),
        );
        Self::set_hash_table_hole_value(
            this,
            internal_UncheckedCast_T_244_a746d::<Hole, HashTableHole>(Heap_CreateReadOnlyObjects_Lambda::call(
                &raw const make_hole,
            )),
        );
        Self::set_promise_hole_value(
            this,
            internal_UncheckedCast_T_244_a746d::<Hole, PromiseHole>(Heap_CreateReadOnlyObjects_Lambda::call(
                &raw const make_hole,
            )),
        );
        Self::set_tdz_hole_value(
            this,
            internal_UncheckedCast_T_244_a746d::<Hole, TdzHole>(Heap_CreateReadOnlyObjects_Lambda::call(
                &raw const make_hole,
            )),
        );
        Self::set_uninitialized_value(
            this,
            internal_UncheckedCast_T_244_a746d::<Hole, UninitializedHole>(Heap_CreateReadOnlyObjects_Lambda::call(
                &raw const make_hole,
            )),
        );
        Self::set_arguments_marker(
            this,
            internal_UncheckedCast_T_244_a746d::<Hole, ArgumentsMarker>(Heap_CreateReadOnlyObjects_Lambda::call(
                &raw const make_hole,
            )),
        );
        Self::set_termination_exception(
            this,
            internal_UncheckedCast_T_244_a746d::<Hole, TerminationException>(Heap_CreateReadOnlyObjects_Lambda::call(
                &raw const make_hole,
            )),
        );
        Self::set_exception(
            this,
            internal_UncheckedCast_T_244_a746d::<Hole, ExceptionHole>(Heap_CreateReadOnlyObjects_Lambda::call(
                &raw const make_hole,
            )),
        );
        Self::set_optimized_out(
            this,
            internal_UncheckedCast_T_244_a746d::<Hole, OptimizedOut>(Heap_CreateReadOnlyObjects_Lambda::call(
                &raw const make_hole,
            )),
        );
        Self::set_stale_register(
            this,
            internal_UncheckedCast_T_244_a746d::<Hole, StaleRegister>(Heap_CreateReadOnlyObjects_Lambda::call(
                &raw const make_hole,
            )),
        );
        // Initialize marker objects used during compilation.
        Self::set_self_reference_marker(
            this,
            internal_UncheckedCast_T_244_a746d::<Hole, SelfReferenceMarker>(Heap_CreateReadOnlyObjects_Lambda::call(
                &raw const make_hole,
            )),
        );
        Self::set_basic_block_counters_marker(
            this,
            internal_UncheckedCast_T_244_a746d::<Hole, BasicBlockCountersMarker>(
                Heap_CreateReadOnlyObjects_Lambda::call(&raw const make_hole),
            ),
        );
        // Allocate an unmappable WasmNull.
        let wasm_null_obj =
            ReadOnlySpace::AllocateRawUnmappableAllocation((*this).read_only_space_, 0, WasmNull::kSize)
                .ToObjectChecked();
        Self::set_wasm_null(this, internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmNull>(wasm_null_obj));
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_CreateReadOnlyObjects_Lambda {
    pub this_: *mut Heap,
    pub roots: ReadOnlyRoots,
    pub factory: *mut Factory,
}

impl Heap_CreateReadOnlyObjects_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> internal_Tagged_c3d49<Hole, Tagged_HeapObject> {
        let hole_obj = ReadOnlySpace::AllocateRawUnmappableAllocation(
            (*(*this).this_).read_only_space_,
            size_of::<TaggedMember_Map>() as i32,
            Hole::kPayloadSize,
        )
        .ToObjectChecked();
        HeapObject::set_map_after_allocation::<Isolate>(
            hole_obj.op_arrow(),
            Heap::isolate((*this).this_),
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>((*this).roots.hole_map()),
            SKIP_WRITE_BARRIER,
        );
        // No need to initialize the payload since it's either empty or unmapped.
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Hole>(hole_obj, SourceLocation::CurrentIfDebug())
    }
}

impl Heap {
    pub unsafe fn CreateMutableApiObjects(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        Self::set_message_listeners(
            this,
            ArrayList::New_Isolate(Self::isolate(this), 2, allocation_type::kOld).internal_op_deref_const_6bcd5(),
        );
    }

    //
    // Support for the API.
    //

    pub unsafe fn CreateReadOnlyApiObjects(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        // Make sure read only heap layout does not depend on the size of
        // ExternalPointer fields.
        let kMaxPossibleInterceptorInfoSize: i32 = 3 * kTaggedSize + 9 * kSystemPointerSize;
        let mut info = Factory::NewInterceptorInfo(
            Isolate::factory(Self::isolate(this)),
            interceptor_kind::kNamed,
            allocation_type::kReadOnly,
        );
        Self::set_noop_named_interceptor_info(this, info.internal_op_deref_const_6bcd5());
        Self::StaticRootsEnsureAllocatedSize(
            this,
            DirectHandle::<HeapObject>::new_T_669::<InterceptorInfo>(info),
            kMaxPossibleInterceptorInfoSize,
        );
        info = Factory::NewInterceptorInfo(
            Isolate::factory(Self::isolate(this)),
            interceptor_kind::kIndexed,
            allocation_type::kReadOnly,
        );
        Self::set_noop_indexed_interceptor_info(this, info.internal_op_deref_const_6bcd5());
        Self::StaticRootsEnsureAllocatedSize(
            this,
            DirectHandle::<HeapObject>::new_T_669::<InterceptorInfo>(info),
            kMaxPossibleInterceptorInfoSize,
        );
    }

    pub unsafe fn CreateInitialMutableObjects(this: *mut Self) {
        let _initial_objects_handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let factory = Isolate::factory(Self::isolate(this));
        let roots = ReadOnlyRoots::new(this);
        // There's no "current microtask" in the beginning.
        Self::set_current_microtask(this, roots.undefined_value().base.base);
        Self::set_weak_refs_keep_during_job(this, roots.undefined_value().base.base);
        Self::set_public_symbol_table(
            this,
            internal_Tagged_c3d49::<RegisteredSymbolTable, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                RegisteredSymbolTable,
            >(roots.empty_symbol_table()),
        );
        Self::set_api_symbol_table(
            this,
            internal_Tagged_c3d49::<RegisteredSymbolTable, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                RegisteredSymbolTable,
            >(roots.empty_symbol_table()),
        );
        Self::set_api_private_symbol_table(
            this,
            internal_Tagged_c3d49::<RegisteredSymbolTable, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                RegisteredSymbolTable,
            >(roots.empty_symbol_table()),
        );
        Self::set_smi_string_cache(
            this,
            SmiStringCache::New_Isolate(Self::isolate(this), SmiStringCache::kInitialSize)
                .internal_op_deref_const_6bcd5(),
        );
        Self::set_double_string_cache(
            this,
            DoubleStringCache::New_Isolate(Self::isolate(this), DoubleStringCache::kInitialSize)
                .internal_op_deref_const_6bcd5(),
        );
        // We only need pointer identity comparisons with valid BigInts, so any
        // non-BigInt will do as initializer value.
        Self::set_cached_bigint_divisor(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base),
        );
        Self::set_next_cached_bigint_divisor(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base),
        );
        // Unchecked to skip failing checks since required roots are uninitialized.
        Self::set_basic_block_profiling_data(
            this,
            internal_Tagged_c3d49::<ArrayList, Tagged_HeapObject>::internal_new_T_768_ad19d::<ArrayList>(
                roots.unchecked_empty_array_list(),
            ),
        );
        // Allocate regexp caches.
        Self::set_string_split_cache(
            this,
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                ResultsCache::kRegExpResultsCacheSize as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            )
            .internal_op_deref_const_a21ff(),
        );
        // Allocated on first use, see EnsureRegExpSplitCache.
        Self::set_regexp_split_cache(
            this,
            internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
                roots.empty_fixed_array(),
            ),
        );
        Self::set_regexp_multiple_cache(
            this,
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                ResultsCache::kRegExpResultsCacheSize as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            )
            .internal_op_deref_const_a21ff(),
        );
        Self::set_regexp_match_global_atom_cache(
            this,
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                ResultsCache_MatchGlobalAtom::kSize as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            )
            .internal_op_deref_const_a21ff(),
        );
        Self::set_detached_contexts(
            this,
            internal_Tagged_c3d49::<WeakArrayList, Tagged_HeapObject>::internal_new_T_768_ad19d::<WeakArrayList>(
                roots.empty_weak_array_list(),
            ),
        );
        Self::set_feedback_vectors_for_profiling_tools(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base),
        );
        Self::set_functions_marked_for_manual_optimization(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base),
        );
        Self::set_functions_marked_for_disabled_eager_inlining(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base),
        );
        Self::set_shared_wasm_memories(
            this,
            internal_Tagged_c3d49::<WeakArrayList, Tagged_HeapObject>::internal_new_T_768_ad19d::<WeakArrayList>(
                roots.empty_weak_array_list(),
            ),
        );
        Self::set_locals_block_list_cache(this, roots.undefined_value().base.base);
        Self::set_wasm_canonical_rtts(
            this,
            internal_Tagged_c3d49::<WeakFixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<WeakFixedArray>(
                roots.empty_weak_fixed_array(),
            ),
        );
        Self::set_wasm_shared_canonical_rtts(
            this,
            internal_Tagged_c3d49::<WeakFixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<WeakFixedArray>(
                roots.empty_weak_fixed_array(),
            ),
        );
        Self::set_script_list(
            this,
            internal_Tagged_c3d49::<WeakArrayList, Tagged_HeapObject>::internal_new_T_768_ad19d::<WeakArrayList>(
                roots.empty_weak_array_list(),
            ),
        );
        Self::set_materialized_objects(
            this,
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                0,
                allocation_type::kOld,
                AllocationHint::new(),
            )
            .internal_op_deref_const_a21ff(),
        );
        // Handling of script id generation is in Heap::NextScriptId().
        Self::set_last_script_id(this, Smi::FromInt(UnboundScript::kNoScriptId));
        Self::set_last_debugging_id(this, Smi::FromInt(DebugInfo::kNoDebuggingId));
        Self::set_last_stack_trace_id(this, Smi::zero());
        Self::set_next_template_serial_number(this, Smi::FromInt(TemplateInfo::kUninitializedSerialNumber));
        // Allocate the empty script.
        let script = DirectHandle::<Script>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewScript_DirectHandle_Union_String__Undefined_ScriptEven_db99e(
                factory as *mut FactoryBase<Factory>,
                DirectHandle_Union_String__Undefined::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
                ),
                script_event_type::kCreate,
            ),
        );
        Script::set_type(script.op_arrow().internal_op_arrow_const_e867b().op_arrow(), script_type::kNative);
        // This is used for exceptions thrown with no stack frames. Such exceptions
        // can be shared everywhere.
        Script::set_origin_options(
            script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ScriptOriginOptions::new_bool(true, false, false, false),
        );
        Self::set_empty_script(this, script.internal_op_deref_const_6bcd5());
        // Protectors
        Self::set_array_buffer_detaching_protector(
            this,
            Factory::NewProtector(factory).internal_op_deref_const_6bcd5(),
        );
        Self::set_array_buffer_mutable_protector(this, Factory::NewProtector(factory).internal_op_deref_const_6bcd5());
        Self::set_array_iterator_protector(this, Factory::NewProtector(factory).internal_op_deref_const_6bcd5());
        Self::set_array_species_protector(this, Factory::NewProtector(factory).internal_op_deref_const_6bcd5());
        Self::set_no_date_time_configuration_change_protector(
            this,
            Factory::NewProtector(factory).internal_op_deref_const_6bcd5(),
        );
        Self::set_is_concat_spreadable_protector(this, Factory::NewProtector(factory).internal_op_deref_const_6bcd5());
        Self::set_map_iterator_protector(this, Factory::NewProtector(factory).internal_op_deref_const_6bcd5());
        Self::set_no_elements_protector(this, Factory::NewProtector(factory).internal_op_deref_const_6bcd5());
        Self::set_mega_dom_protector(this, Factory::NewProtector(factory).internal_op_deref_const_6bcd5());
        Self::set_no_profiling_protector(this, Factory::NewProtector(factory).internal_op_deref_const_6bcd5());
        Self::set_no_undetectable_objects_protector(
            this,
            Factory::NewProtector(factory).internal_op_deref_const_6bcd5(),
        );
        Self::set_promise_hook_protector(this, Factory::NewProtector(factory).internal_op_deref_const_6bcd5());
        Self::set_promise_resolve_protector(this, Factory::NewProtector(factory).internal_op_deref_const_6bcd5());
        Self::set_promise_species_protector(this, Factory::NewProtector(factory).internal_op_deref_const_6bcd5());
        Self::set_promise_then_protector(this, Factory::NewProtector(factory).internal_op_deref_const_6bcd5());
        Self::set_regexp_species_protector(this, Factory::NewProtector(factory).internal_op_deref_const_6bcd5());
        Self::set_set_iterator_protector(this, Factory::NewProtector(factory).internal_op_deref_const_6bcd5());
        Self::set_string_iterator_protector(this, Factory::NewProtector(factory).internal_op_deref_const_6bcd5());
        Self::set_string_length_protector(this, Factory::NewProtector(factory).internal_op_deref_const_6bcd5());
        Self::set_string_wrapper_to_primitive_protector(
            this,
            Factory::NewProtector(factory).internal_op_deref_const_6bcd5(),
        );
        Self::set_number_string_not_regexp_like_protector(
            this,
            Factory::NewProtector(factory).internal_op_deref_const_6bcd5(),
        );
        Self::set_typed_array_species_protector(this, Factory::NewProtector(factory).internal_op_deref_const_6bcd5());
        Self::set_serialized_objects(this, roots.empty_fixed_array().base.base);
        Self::set_serialized_global_proxy_sizes(
            this,
            internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
                roots.empty_fixed_array(),
            ),
        );
        // Evaluate the hash values which will then be cached in the strings.
        Name::EnsureHash(
            FactoryBase::<Factory>::internal_zero_string_c9166(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            )
            .internal_op_arrow_const_e867b()
            .op_arrow() as *mut Name,
        );
        Name::EnsureHash(
            FactoryBase::<Factory>::internal_one_string_4ef42(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            )
            .internal_op_arrow_const_e867b()
            .op_arrow() as *mut Name,
        );
        // Initialize builtins constants table.
        Self::set_builtins_constants_table(
            this,
            internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
                roots.empty_fixed_array(),
            ),
        );
        // Initialize descriptor cache.
        DescriptorLookupCache::Clear(Isolate::descriptor_lookup_cache((*this).isolate_));
        // Initialize compilation cache.
        CompilationCache::Clear(Isolate::compilation_cache((*this).isolate_));
        // Error.stack accessor callbacks and their SharedFunctionInfos:
        let mut function_template = ApiNatives::CreateAccessorFunctionTemplateInfo(
            (*this).isolate_,
            Some(Accessors::ErrorStackGetter),
            0,
            side_effect_type::kHasSideEffect,
        );
        FunctionTemplateInfo::SealAndPrepareForPromotionToReadOnly((*this).isolate_, function_template);
        Self::set_error_stack_getter_fun_template(this, function_template.internal_op_deref_const_6bcd5());
        function_template = ApiNatives::CreateAccessorFunctionTemplateInfo(
            (*this).isolate_,
            Some(Accessors::ErrorStackSetter),
            1,
            side_effect_type::kHasSideEffectToReceiver,
        );
        FunctionTemplateInfo::SealAndPrepareForPromotionToReadOnly((*this).isolate_, function_template);
        Self::set_error_stack_setter_fun_template(this, function_template.internal_op_deref_const_6bcd5());
        // Create internal SharedFunctionInfos.
        // Async functions:
        let mut info = CreateSharedFunctionInfo(
            Self::isolate(this),
            builtin::AsyncFunctionAwaitRejectClosure,
            1,
            function_kind::kNormalFunction,
        );
        Self::set_async_function_await_reject_closure_shared_fun(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            Self::isolate(this),
            builtin::AsyncFunctionAwaitResolveClosure,
            1,
            function_kind::kNormalFunction,
        );
        Self::set_async_function_await_resolve_closure_shared_fun(this, info.internal_op_deref_const_6bcd5());
        // Async generators:
        let mut info = CreateSharedFunctionInfo(
            Self::isolate(this),
            builtin::AsyncGeneratorAwaitResolveClosure,
            1,
            function_kind::kNormalFunction,
        );
        Self::set_async_generator_await_resolve_closure_shared_fun(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            Self::isolate(this),
            builtin::AsyncGeneratorAwaitRejectClosure,
            1,
            function_kind::kNormalFunction,
        );
        Self::set_async_generator_await_reject_closure_shared_fun(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            Self::isolate(this),
            builtin::AsyncGeneratorYieldWithAwaitResolveClosure,
            1,
            function_kind::kNormalFunction,
        );
        Self::set_async_generator_yield_with_await_resolve_closure_shared_fun(
            this,
            info.internal_op_deref_const_6bcd5(),
        );
        info = CreateSharedFunctionInfo(
            Self::isolate(this),
            builtin::AsyncGeneratorReturnResolveClosure,
            1,
            function_kind::kNormalFunction,
        );
        Self::set_async_generator_return_resolve_closure_shared_fun(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            Self::isolate(this),
            builtin::AsyncGeneratorReturnClosedResolveClosure,
            1,
            function_kind::kNormalFunction,
        );
        Self::set_async_generator_return_closed_resolve_closure_shared_fun(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            Self::isolate(this),
            builtin::AsyncGeneratorReturnClosedRejectClosure,
            1,
            function_kind::kNormalFunction,
        );
        Self::set_async_generator_return_closed_reject_closure_shared_fun(this, info.internal_op_deref_const_6bcd5());
        // AsyncIterator:
        let mut info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::AsyncIteratorValueUnwrap,
            1,
            function_kind::kNormalFunction,
        );
        Self::set_async_iterator_value_unwrap_shared_fun(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::AsyncIteratorPrototypeAsyncDisposeResolveClosure,
            0,
            function_kind::kNormalFunction,
        );
        Self::set_async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
            this,
            info.internal_op_deref_const_6bcd5(),
        );
        // AsyncFromSyncIterator:
        let mut info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::AsyncFromSyncIteratorCloseSyncAndRethrow,
            1,
            function_kind::kNormalFunction,
        );
        Self::set_async_from_sync_iterator_close_sync_and_rethrow_shared_fun(
            this,
            info.internal_op_deref_const_6bcd5(),
        );
        // Promises:
        let mut info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::PromiseCapabilityDefaultResolve,
            1,
            function_kind::kConciseMethod,
        );
        SharedFunctionInfo::set_native(info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        SharedFunctionInfo::set_function_map_index(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Context::FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX as i32,
        );
        Self::set_promise_capability_default_resolve_shared_fun(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::PromiseCapabilityDefaultReject,
            1,
            function_kind::kConciseMethod,
        );
        SharedFunctionInfo::set_native(info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        SharedFunctionInfo::set_function_map_index(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Context::FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX as i32,
        );
        Self::set_promise_capability_default_reject_shared_fun(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::PromiseGetCapabilitiesExecutor,
            2,
            function_kind::kNormalFunction,
        );
        Self::set_promise_get_capabilities_executor_shared_fun(this, info.internal_op_deref_const_6bcd5());
        // Promises / finally:
        let mut info = CreateSharedFunctionInfo(
            Self::isolate(this),
            builtin::PromiseThenFinally,
            1,
            function_kind::kNormalFunction,
        );
        SharedFunctionInfo::set_native(info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        Self::set_promise_then_finally_shared_fun(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            Self::isolate(this),
            builtin::PromiseCatchFinally,
            1,
            function_kind::kNormalFunction,
        );
        SharedFunctionInfo::set_native(info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        Self::set_promise_catch_finally_shared_fun(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            Self::isolate(this),
            builtin::PromiseValueThunkFinally,
            0,
            function_kind::kNormalFunction,
        );
        Self::set_promise_value_thunk_finally_shared_fun(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            Self::isolate(this),
            builtin::PromiseThrowerFinally,
            0,
            function_kind::kNormalFunction,
        );
        Self::set_promise_thrower_finally_shared_fun(this, info.internal_op_deref_const_6bcd5());
        // Promise combinators:
        let mut info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::PromiseAllResolveElementClosure,
            1,
            function_kind::kNormalFunction,
        );
        Self::set_promise_all_resolve_element_closure_shared_fun(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::PromiseAllSettledResolveElementClosure,
            1,
            function_kind::kNormalFunction,
        );
        Self::set_promise_all_settled_resolve_element_closure_shared_fun(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::PromiseAllSettledRejectElementClosure,
            1,
            function_kind::kNormalFunction,
        );
        Self::set_promise_all_settled_reject_element_closure_shared_fun(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::PromiseAnyRejectElementClosure,
            1,
            function_kind::kNormalFunction,
        );
        Self::set_promise_any_reject_element_closure_shared_fun(this, info.internal_op_deref_const_6bcd5());
        // ProxyRevoke:
        let mut info =
            CreateSharedFunctionInfo((*this).isolate_, builtin::ProxyRevoke, 0, function_kind::kNormalFunction);
        Self::set_proxy_revoke_shared_fun(this, info.internal_op_deref_const_6bcd5());
        // ShadowRealm:
        let mut info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::ShadowRealmImportValueFulfilled,
            1,
            function_kind::kNormalFunction,
        );
        Self::set_shadow_realm_import_value_fulfilled_shared_fun(this, info.internal_op_deref_const_6bcd5());
        // SourceTextModule:
        let mut info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::CallAsyncModuleFulfilled,
            0,
            function_kind::kNormalFunction,
        );
        Self::set_source_text_module_execute_async_module_fulfilled_sfi(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::CallAsyncModuleRejected,
            0,
            function_kind::kNormalFunction,
        );
        Self::set_source_text_module_execute_async_module_rejected_sfi(this, info.internal_op_deref_const_6bcd5());
        // Array.fromAsync:
        let mut info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::ArrayFromAsyncIterableOnFulfilled,
            1,
            function_kind::kNormalFunction,
        );
        Self::set_array_from_async_iterable_on_fulfilled_shared_fun(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::ArrayFromAsyncIterableOnRejected,
            1,
            function_kind::kNormalFunction,
        );
        Self::set_array_from_async_iterable_on_rejected_shared_fun(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::ArrayFromAsyncArrayLikeOnFulfilled,
            1,
            function_kind::kNormalFunction,
        );
        Self::set_array_from_async_array_like_on_fulfilled_shared_fun(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::ArrayFromAsyncArrayLikeOnRejected,
            1,
            function_kind::kNormalFunction,
        );
        Self::set_array_from_async_array_like_on_rejected_shared_fun(this, info.internal_op_deref_const_6bcd5());
        // Async Disposable Stack
        let mut info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::AsyncDisposableStackOnFulfilled,
            0,
            function_kind::kNormalFunction,
        );
        Self::set_async_disposable_stack_on_fulfilled_shared_fun(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::AsyncDisposableStackOnRejected,
            0,
            function_kind::kNormalFunction,
        );
        Self::set_async_disposable_stack_on_rejected_shared_fun(this, info.internal_op_deref_const_6bcd5());
        info = CreateSharedFunctionInfo(
            (*this).isolate_,
            builtin::AsyncDisposeFromSyncDispose,
            0,
            function_kind::kNormalFunction,
        );
        Self::set_async_dispose_from_sync_dispose_shared_fun(this, info.internal_op_deref_const_6bcd5());
        // Trusted roots:
        // TODO(saelo): these would ideally be read-only and shared, but we currently
        // don't have a trusted RO space.
        Self::set_empty_trusted_byte_array(
            this,
            TrustedByteArray::New_Isolate((*this).isolate_, 0, allocation_type::kTrusted)
                .internal_op_deref_const_a21ff(),
        );
        Self::set_empty_trusted_fixed_array(
            this,
            TrustedFixedArray::New_Isolate((*this).isolate_, 0, allocation_type::kTrusted)
                .internal_op_deref_const_a21ff(),
        );
        Self::set_empty_trusted_weak_fixed_array(
            this,
            TrustedWeakFixedArray::New_Isolate((*this).isolate_, 0).internal_op_deref_const_a21ff(),
        );
        Self::set_empty_protected_fixed_array(
            this,
            ProtectedFixedArray::New_Isolate((*this).isolate_, 0).internal_op_deref_const_a21ff(),
        );
        Self::set_empty_protected_weak_fixed_array(
            this,
            ProtectedWeakFixedArray::New_Isolate((*this).isolate_, 0).internal_op_deref_const_a21ff(),
        );
        Self::set_empty_wasm_dispatch_table(
            this,
            Factory::NewWasmDispatchTable(
                Isolate::factory((*this).isolate_),
                0,
                kWasmFuncRef.base.to_CanonicalValueType(),
            )
            .internal_op_deref_const_6bcd5(),
        );
        Self::set_js_to_wasm_wrappers(this, Self::empty_protected_weak_fixed_array(this));
    }

    pub unsafe fn CreateInternalAccessorInfoObjects(this: *mut Self) {
        let isolate = Self::isolate(this);
        let _scope = rt::scoped(HandleScope::new(isolate));
        // not used
        let mut accessor_info = Accessors::MakeArgumentsIteratorInfo(isolate);
        *RootsTable::op_index(Self::roots_table(this), root_index::kArgumentsIteratorAccessor) =
            HeapObject::ptr(accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        accessor_info = Accessors::MakeArrayLengthInfo(isolate);
        *RootsTable::op_index(Self::roots_table(this), root_index::kArrayLengthAccessor) =
            HeapObject::ptr(accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        accessor_info = Accessors::MakeBoundFunctionLengthInfo(isolate);
        *RootsTable::op_index(Self::roots_table(this), root_index::kBoundFunctionLengthAccessor) =
            HeapObject::ptr(accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        accessor_info = Accessors::MakeBoundFunctionNameInfo(isolate);
        *RootsTable::op_index(Self::roots_table(this), root_index::kBoundFunctionNameAccessor) =
            HeapObject::ptr(accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        accessor_info = Accessors::MakeFunctionNameInfo(isolate);
        *RootsTable::op_index(Self::roots_table(this), root_index::kFunctionNameAccessor) =
            HeapObject::ptr(accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        accessor_info = Accessors::MakeFunctionLengthInfo(isolate);
        *RootsTable::op_index(Self::roots_table(this), root_index::kFunctionLengthAccessor) =
            HeapObject::ptr(accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        accessor_info = Accessors::MakeFunctionPrototypeInfo(isolate);
        *RootsTable::op_index(Self::roots_table(this), root_index::kFunctionPrototypeAccessor) =
            HeapObject::ptr(accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        accessor_info = Accessors::MakeModuleNamespaceEntryInfo(isolate);
        *RootsTable::op_index(Self::roots_table(this), root_index::kModuleNamespaceEntryAccessor) =
            HeapObject::ptr(accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        accessor_info = Accessors::MakeStringLengthInfo(isolate);
        *RootsTable::op_index(Self::roots_table(this), root_index::kStringLengthAccessor) =
            HeapObject::ptr(accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        accessor_info = Accessors::MakeValueUnavailableInfo(isolate);
        *RootsTable::op_index(Self::roots_table(this), root_index::kValueUnavailableAccessor) =
            HeapObject::ptr(accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        accessor_info = Accessors::MakeWrappedFunctionLengthInfo(isolate);
        *RootsTable::op_index(Self::roots_table(this), root_index::kWrappedFunctionLengthAccessor) =
            HeapObject::ptr(accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        accessor_info = Accessors::MakeWrappedFunctionNameInfo(isolate);
        *RootsTable::op_index(Self::roots_table(this), root_index::kWrappedFunctionNameAccessor) =
            HeapObject::ptr(accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        accessor_info = Accessors::MakeInstantiateLazyClosureInfo(isolate);
        *RootsTable::op_index(Self::roots_table(this), root_index::kInstantiateLazyClosureAccessor) =
            HeapObject::ptr(accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        // not used
        AccessorInfo::set_getter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kArgumentsIteratorAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kArgumentsIteratorAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kArrayLengthAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kArrayLengthAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kBoundFunctionLengthAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kBoundFunctionLengthAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kBoundFunctionNameAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kBoundFunctionNameAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kFunctionNameAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kFunctionNameAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kFunctionLengthAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kFunctionLengthAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kFunctionPrototypeAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kFunctionPrototypeAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kModuleNamespaceEntryAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kModuleNamespaceEntryAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kStringLengthAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kStringLengthAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kValueUnavailableAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kValueUnavailableAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kWrappedFunctionLengthAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kWrappedFunctionLengthAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kWrappedFunctionNameAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kWrappedFunctionNameAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasSideEffectToReceiver,
        );
        AccessorInfo::set_getter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kInstantiateLazyClosureAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasNoSideEffect,
        );
        AccessorInfo::set_setter_side_effect_type(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                Tagged_Object::new_usize(*RootsTable::op_index(
                    Self::roots_table(this),
                    root_index::kInstantiateLazyClosureAccessor,
                )),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            side_effect_type::kHasSideEffectToReceiver,
        );
    }
}
