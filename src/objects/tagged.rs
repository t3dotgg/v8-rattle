// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged.h

use crate::include::v8_internal::{Internals, kHeapObjectTag, kNullAddress, kSmiTagSize, kWeakHeapObjectTag};
use crate::include::v8_wasm::WasmStreaming;
use crate::lib::third_party::icu::source::common::unicode::brkiter::BreakIterator;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::i18n::unicode::coll::Collator;
use crate::lib::third_party::icu::source::i18n::unicode::dtitvfmt::DateIntervalFormat;
use crate::lib::third_party::icu::source::i18n::unicode::listformatter::ListFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::LocalizedNumberFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::reldatefmt::RelativeDateTimeFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::smpdtfmt::SimpleDateFormat;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Instant::Instant;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime;
use crate::src::codegen::source_position::InliningPosition;
use crate::src::common::globals::{HeapObjectReferenceType, heap_object_reference_type};
use crate::src::execution::futex_emulation::FutexManagedObjectWaitList;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::numbers::math_random::MathRandom_State;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessCheckInfo, InterceptorInfo};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::ContextCell;
use crate::src::objects::debug_objects::{CoverageInfo, StackTraceInfo};
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{
    Dictionary, GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape, NumberDictionary,
    NumberDictionaryShape, SimpleNameDictionary, SimpleNameDictionaryShape, SimpleNumberDictionary,
    SimpleNumberDictionaryShape,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TrustedFixedArray, WeakArrayList, WeakFixedArray};
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray, FixedIntegerArrayBase, TrustedByteArray};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::RegisteredSymbolTable;
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{
    ArgumentsMarker, BasicBlockCountersMarker, ExceptionHole, HashTableHole, Hole, OptimizedOut, PromiseHole,
    PropertyCellHole, SelfReferenceMarker, StaleRegister, TdzHole, TerminationException, TheHole, UninitializedHole,
};
use crate::src::objects::intl_objects::IcuBreakIteratorWithText;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_display_names::DisplayNamesInternal;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::AsyncGeneratorRequest;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_plural_rules_internal::PluralRulesInternal;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_temporal_objects::JSTemporalZonedDateTime;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, WeakCell};
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, PrototypeSharedClosureInfo,
};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedBase, Managed, TrustedManaged};
use crate::src::objects::map::Map;
use crate::src::objects::module::{JSModuleNamespace, Module, internal_Module_InState_25c13};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::ordered_hash_table::{
    OrderedHashMap, OrderedHashSet, OrderedNameDictionary, SmallOrderedHashMap, SmallOrderedHashSet,
    SmallOrderedHashTableImpl, SmallOrderedNameDictionary,
};
use crate::src::objects::pod_array::{PodArray, TrustedPodArray};
use crate::src::objects::promise::PromiseReaction;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{
    InterpreterData, SharedFunctionInfo, SharedFunctionInfoWrapper, UncompiledData, UncompiledDataWithPreparseData,
    UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::string_set::StringSet;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::{FunctionTemplateInfo, FunctionTemplateRareData, ObjectTemplateInfo};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{
    HeapObjectReference, JSAny, MaybeObject, Union_2cbb, Union_BytecodeArray_0e2d, Union_FixedArray_Weak_ByteArray,
    Union_FixedArray_Weak_FixedArray, Union_Null_Weak_Map, Union_Smi_5528, Union_Smi_Cell_Weak_JSArrayBufferView,
    Union_Smi_HeapNumber_0d75, Union_Smi_Map_Weak_Map, Union_Smi_Map_Weak_Map_07c1, Union_Smi_Weak_FixedArray,
    Union_TransitionArray_Map_Weak_Map, Union_Weak_FixedArray_ByteArray, Union_Weak_FixedArray_Weak_ByteArray,
    internal_Union_e13b5,
};
use crate::src::runtime::runtime_test::CodeCacheForTesting;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::WireBytesRef;
use crate::src::wasm::wasm_objects::{
    WasmCapiFunctionData, WasmCustomMapWrapper, WasmDispatchTableData, WasmExportedFunctionData, WasmFunctionData,
    WasmImportData, WasmNull, WasmStruct, WasmTrustedInstanceData,
};
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
#[cfg(feature = "shell")]
use crate::src::d8::d8::{ModuleEmbedderData, Worker};
#[cfg(feature = "testing")]
use crate::src::wasm::c_api::{FuncData, ManagedData};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_unittest::DeleteNative;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::managed_unittest::{DeleteCounter, WithSharedManagedTag};

/// Weak<T> represents a reference to T that is weak.
///
/// Weak doesn't really exist by itself, but is rather a sentinel type for
/// templates on tagged interfaces (like Tagged). For example, where Tagged<T>
/// represents a strong reference to T, Tagged<Weak<T>> represents a
/// potentially weak reference to T, and it is the responsibility of the Tagged
/// interface to provide some mechanism (likely template specialization) to
/// distinguish between the two and provide accessors to the T reference itself
/// (which will always be strong).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Weak<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

/// ReadOnly<T> represents a reference to T that is known to live in
/// ReadOnlySpace.
///
/// Like Weak<T>, ReadOnly<T> is a sentinel type for templates on tagged
/// interfaces (like Tagged and Handle). Because every read-only T is also a
/// valid T, ReadOnly<T> is a subtype of T (as well as ReadOnly<U> for any U
/// that T is a subtype of).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnly<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

/// ClearedWeakValue is a sentinel type for cleared weak values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearedWeakValue {
    pub _empty: u8,
}

/// Specialization for Object, where it's unknown whether this is a Smi or a
/// HeapObject.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Object {
    pub base: TaggedImpl<1, usize>,
}

impl Tagged_Object {
    /// Allow Tagged<Object> to be created from any address.
    #[inline(always)]
    pub unsafe fn new_usize(o: usize) -> Self { Self { base: TaggedImpl::<1, usize>::new_T(o) } }

    /// Allow explicit uninitialized initialization.
    /// TODO(leszeks): Consider zapping this instead, since it's odd that
    /// Tagged<Object> implicitly initialises to Smi::zero().
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl::<1, usize>::new_T(kNullAddress) } }

    /// Allow implicit conversion from const HeapObject* to Tagged<Object>.
    /// TODO(leszeks): Make this more const-correct.
    /// TODO(leszeks): Consider making this an explicit conversion.
    /// NOLINTNEXTLINE
    #[inline(always)]
    pub unsafe fn new_HeapObject_ptr(ptr: *const HeapObject) -> Self {
        Self::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize))
    }

    /// Implicit conversion for subclasses -- all classes are subclasses of Object,
    /// so allow all tagged pointers.
    /// NOLINTNEXTLINE
    #[inline(always)]
    pub unsafe fn new_TaggedImpl_1_usize(other: TaggedImpl<1, usize>) -> Self {
        Self { base: TaggedImpl::<1, usize>::new_T(other.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: TaggedImpl<1, usize>) -> *mut Self {
        *this = Self::new_TaggedImpl_1_usize(other);
        this
    }
}

/// Specialization for Smi disallowing any implicit creation or access via ->,
/// but offering instead a cast from Object and an int32_t value() method.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Smi {
    pub base: TaggedImpl<1, usize>,
}

impl Tagged_Smi {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl::<1, usize>::internal_new_ad9d5() } }

    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: TaggedImpl::<1, usize>::new_T(ptr) } }

    #[inline(always)]
    pub unsafe fn value(self) -> i32 { Internals::SmiValue(self.base.ptr()) }
}

/// Specialization for TaggedIndex disallowing any implicit creation or access
/// via ->, but offering instead a cast from Object and an intptr_t value()
/// method.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TaggedIndex {
    pub base: TaggedImpl<1, usize>,
}

impl Tagged_TaggedIndex {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: TaggedImpl::<1, usize>::new_T(ptr) } }

    /// Returns the integer value.
    #[inline(always)]
    pub unsafe fn value(self) -> isize {
        // Truncate and shift down (requires >> to be sign extending).
        (self.base.ptr() as isize).wrapping_shr(kSmiTagSize as u32)
    }
}

/// Specialization for HeapObject, to group together functions shared between all
/// HeapObjects
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_HeapObject {
    pub base: TaggedImpl<1, usize>,
}

impl Tagged_HeapObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl::<1, usize>::internal_new_ad9d5() } }

    /// Allow implicit conversion from const HeapObject* to
    /// Tagged<HeapObject>.
    /// TODO(leszeks): Make this more const-correct.
    /// TODO(leszeks): Consider making this an explicit conversion.
    /// NOLINTNEXTLINE
    #[inline(always)]
    pub unsafe fn new_HeapObject_ptr(ptr: *const HeapObject) -> Self {
        Self::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize))
    }

    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.base.ptr() as u32 == kNullAddress as u32 }

    #[inline(always)]
    pub unsafe fn IsHeapObject(self) -> bool { !self.is_null() }

    #[inline]
    pub unsafe fn address(self) -> usize { self.base.ptr().wrapping_sub(kHeapObjectTag as usize) }

    #[inline(always)]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: TaggedImpl::<1, usize>::new_T(ptr) } }
}

/// Specialization for Weak<HeapObject>, to group together functions shared
/// between all HeapObjects
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_HeapObject {
    pub base: TaggedImpl<0, usize>,
}

impl Tagged_Weak_HeapObject {
    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn new_T<T: Copy>(other: internal_Tagged_91371<Weak<T>>) -> Self {
        Self { base: TaggedImpl::<0, usize>::new_T(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn IsSmi(self) -> bool { false }

    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: TaggedImpl::<0, usize>::new_T(ptr) } }
}

/// Generic Tagged<T> for Unions. This doesn't allow direct access to the object,
/// aside from casting.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Tagged_351e1<T, U> {
    pub base: U,
    pub _of: std::marker::PhantomData<T>,
}

pub type Tagged_Union_ArrayList_Undefined =
    internal_Tagged_351e1<internal_Union_e13b5<ArrayList, Undefined>, Tagged_HeapObject>;

pub type Tagged_531d = internal_Tagged_351e1<internal_Union_e13b5<AsyncGeneratorRequest, Undefined>, Tagged_HeapObject>;

pub type Tagged_Union_ByteArray_FixedArray =
    internal_Tagged_351e1<internal_Union_e13b5<ByteArray, FixedArray>, Tagged_HeapObject>;

pub type Tagged_5761 = internal_Tagged_351e1<internal_Union_e13b5<BytecodeArray, InterpreterData>, Tagged_HeapObject>;

pub type Tagged_Union_Cell_Undefined = internal_Tagged_351e1<internal_Union_e13b5<Cell, Undefined>, Tagged_HeapObject>;

pub type Tagged_Union_Code_BytecodeArray =
    internal_Tagged_351e1<internal_Union_e13b5<Code, BytecodeArray>, Tagged_HeapObject>;

pub type Tagged_Union_CoverageInfo_Undefined =
    internal_Tagged_351e1<internal_Union_e13b5<CoverageInfo, Undefined>, Tagged_HeapObject>;

pub type Tagged_Union_DependentCode_Map =
    internal_Tagged_351e1<internal_Union_e13b5<DependentCode, Map>, Tagged_HeapObject>;

pub type Tagged_Union_DescriptorArray_WasmStruct =
    internal_Tagged_351e1<internal_Union_e13b5<DescriptorArray, WasmStruct>, Tagged_HeapObject>;

pub type Tagged_Union_ExceptionHole_String_ =
    internal_Tagged_351e1<internal_Union_e13b5<ExceptionHole, String_>, Tagged_HeapObject>;

pub type Tagged_Union_FixedArray_ByteArray =
    internal_Tagged_351e1<internal_Union_e13b5<FixedArray, ByteArray>, Tagged_HeapObject>;

pub type Tagged_803d = internal_Tagged_351e1<internal_Union_e13b5<FixedArray, NumberDictionary>, Tagged_HeapObject>;

pub type Tagged_Union_FixedArray_Weak_ByteArray =
    internal_Tagged_351e1<Union_FixedArray_Weak_ByteArray, TaggedImpl<0, usize>>;

pub type Tagged_Union_FixedArray_Weak_FixedArray =
    internal_Tagged_351e1<Union_FixedArray_Weak_FixedArray, TaggedImpl<0, usize>>;

pub type Tagged_Union_FunctionTemplateInfo_Null =
    internal_Tagged_351e1<internal_Union_e13b5<FunctionTemplateInfo, Null>, Tagged_HeapObject>;

pub type Tagged_24bc = internal_Tagged_351e1<internal_Union_e13b5<FunctionTemplateInfo, Undefined>, Tagged_HeapObject>;

pub type Tagged_17a2 =
    internal_Tagged_351e1<internal_Union_e13b5<FunctionTemplateRareData, Undefined>, Tagged_HeapObject>;

pub type Tagged_e6f4 =
    internal_Tagged_351e1<internal_Union_e13b5<HeapNumber, UninitializedHeapNumber>, Tagged_HeapObject>;

pub type Tagged_HeapObjectReference = internal_Tagged_351e1<HeapObjectReference, TaggedImpl<0, usize>>;

pub type Tagged_Union_JSArrayBuffer_Undefined =
    internal_Tagged_351e1<internal_Union_e13b5<JSArrayBuffer, Undefined>, Tagged_HeapObject>;

pub type Tagged_142c =
    internal_Tagged_351e1<internal_Union_e13b5<JSFinalizationRegistry, Undefined>, Tagged_HeapObject>;

pub type Tagged_Union_JSFunction_Smi = internal_Tagged_351e1<internal_Union_e13b5<JSFunction, Smi>, Tagged_Object>;

pub type Tagged_Union_JSFunction_Undefined =
    internal_Tagged_351e1<internal_Union_e13b5<JSFunction, Undefined>, Tagged_HeapObject>;

pub type Tagged_0862 = internal_Tagged_351e1<internal_Union_e13b5<JSModuleNamespace, Undefined>, Tagged_HeapObject>;

pub type Tagged_Union_JSObject_JSProxy =
    internal_Tagged_351e1<internal_Union_e13b5<JSObject, JSProxy>, Tagged_HeapObject>;

pub type Tagged_Union_JSObject_TheHole =
    internal_Tagged_351e1<internal_Union_e13b5<JSObject, TheHole>, Tagged_HeapObject>;

pub type Tagged_JSObjectOrUndefined =
    internal_Tagged_351e1<internal_Union_e13b5<JSObject, Undefined>, Tagged_HeapObject>;

pub type Tagged_Union_JSPromise_Undefined =
    internal_Tagged_351e1<internal_Union_e13b5<JSPromise, Undefined>, Tagged_HeapObject>;

pub type Tagged_JSPrototype = internal_Tagged_351e1<internal_Union_e13b5<JSReceiver, Null>, Tagged_HeapObject>;

pub type Tagged_Union_JSReceiver_Undefined =
    internal_Tagged_351e1<internal_Union_e13b5<JSReceiver, Undefined>, Tagged_HeapObject>;

pub type Tagged_6463 = internal_Tagged_351e1<internal_Union_e13b5<JSTemporalZonedDateTime, Null>, Tagged_HeapObject>;

pub type Tagged_Union_Map_PropertyCell =
    internal_Tagged_351e1<internal_Union_e13b5<Map, PropertyCell>, Tagged_HeapObject>;

pub type Tagged_Union_Name_Smi = internal_Tagged_351e1<internal_Union_e13b5<Name, Smi>, Tagged_Object>;

pub type Tagged_Union_Name_Undefined = internal_Tagged_351e1<internal_Union_e13b5<Name, Undefined>, Tagged_HeapObject>;

pub type Tagged_Union_Null_Weak_Map = internal_Tagged_351e1<Union_Null_Weak_Map, TaggedImpl<0, usize>>;

pub type Tagged_Union_Object_Hole = internal_Tagged_351e1<internal_Union_e13b5<Object, Hole>, Tagged_Object>;

pub type Tagged_faf3 =
    internal_Tagged_351e1<internal_Union_e13b5<PrototypeSharedClosureInfo, Undefined>, Tagged_HeapObject>;

pub type Tagged_5b2e = internal_Tagged_351e1<Union_2cbb, TaggedImpl<0, usize>>;

pub type Tagged_Union_ScopeInfo_TheHole =
    internal_Tagged_351e1<internal_Union_e13b5<ScopeInfo, TheHole>, Tagged_HeapObject>;

pub type Tagged_Union_ScopeInfo_Undefined =
    internal_Tagged_351e1<internal_Union_e13b5<ScopeInfo, Undefined>, Tagged_HeapObject>;

pub type Tagged_Union_SharedFunctionInfo_Script =
    internal_Tagged_351e1<internal_Union_e13b5<SharedFunctionInfo, Script>, Tagged_HeapObject>;

pub type Tagged_99d4 = internal_Tagged_351e1<internal_Union_e13b5<SharedFunctionInfo, Undefined>, Tagged_HeapObject>;

pub type Tagged_Union_Smi_AllocationSite =
    internal_Tagged_351e1<internal_Union_e13b5<Smi, AllocationSite>, Tagged_Object>;

pub type Tagged_Union_Smi_ByteArray = internal_Tagged_351e1<internal_Union_e13b5<Smi, ByteArray>, Tagged_Object>;

pub type Tagged_Union_Smi_BytecodeArray =
    internal_Tagged_351e1<internal_Union_e13b5<Smi, BytecodeArray>, Tagged_Object>;

pub type Tagged_ac1b = internal_Tagged_351e1<Union_Smi_Cell_Weak_JSArrayBufferView, TaggedImpl<0, usize>>;

pub type Tagged_Union_Smi_Cell = internal_Tagged_351e1<internal_Union_e13b5<Smi, Cell>, Tagged_Object>;

pub type Tagged_Union_Smi_Code = internal_Tagged_351e1<internal_Union_e13b5<Smi, Code>, Tagged_Object>;

pub type Tagged_Union_Smi_CppGCManagedBase =
    internal_Tagged_351e1<internal_Union_e13b5<Smi, CppGCManagedBase>, Tagged_Object>;

pub type Tagged_Union_Smi_FixedArray = internal_Tagged_351e1<internal_Union_e13b5<Smi, FixedArray>, Tagged_Object>;

pub type Tagged_Union_Smi_Foreign = internal_Tagged_351e1<internal_Union_e13b5<Smi, Foreign>, Tagged_Object>;

pub type Tagged_5b87 = internal_Tagged_351e1<Union_Smi_HeapNumber_0d75, TaggedImpl<0, usize>>;

pub type Tagged_Number = internal_Tagged_351e1<internal_Union_e13b5<Smi, HeapNumber>, Tagged_Object>;

pub type Tagged_MaybeObject = internal_Tagged_351e1<MaybeObject, TaggedImpl<0, usize>>;

pub type Tagged_Union_Smi_Hole = internal_Tagged_351e1<internal_Union_e13b5<Smi, Hole>, Tagged_Object>;

pub type Tagged_Union_Smi_JSFunction = internal_Tagged_351e1<internal_Union_e13b5<Smi, JSFunction>, Tagged_Object>;

pub type Tagged_Union_Smi_JSObject = internal_Tagged_351e1<internal_Union_e13b5<Smi, JSObject>, Tagged_Object>;

pub type Tagged_Union_Smi_LoadHandler = internal_Tagged_351e1<internal_Union_e13b5<Smi, LoadHandler>, Tagged_Object>;

pub type Tagged_9f24 = internal_Tagged_351e1<Union_Smi_Map_Weak_Map_07c1, TaggedImpl<0, usize>>;

pub type Tagged_Union_Smi_Map_Weak_Map = internal_Tagged_351e1<Union_Smi_Map_Weak_Map, TaggedImpl<0, usize>>;

pub type Tagged_Union_Smi_Map = internal_Tagged_351e1<internal_Union_e13b5<Smi, Map>, Tagged_Object>;

pub type Tagged_Union_Smi_PromiseReaction =
    internal_Tagged_351e1<internal_Union_e13b5<Smi, PromiseReaction>, Tagged_Object>;

pub type Tagged_Union_Smi_SharedFunctionInfo =
    internal_Tagged_351e1<internal_Union_e13b5<Smi, SharedFunctionInfo>, Tagged_Object>;

pub type Tagged_d2ec = internal_Tagged_351e1<internal_Union_e13b5<Smi, SharedFunctionInfoWrapper>, Tagged_Object>;

pub type Tagged_Union_Smi_String_ = internal_Tagged_351e1<internal_Union_e13b5<Smi, String_>, Tagged_Object>;

pub type Tagged_Union_Smi_TrustedByteArray =
    internal_Tagged_351e1<internal_Union_e13b5<Smi, TrustedByteArray>, Tagged_Object>;

pub type Tagged_Union_Smi_TrustedFixedArray =
    internal_Tagged_351e1<internal_Union_e13b5<Smi, TrustedFixedArray>, Tagged_Object>;

pub type Tagged_8d14 = internal_Tagged_351e1<Union_Smi_5528, TaggedImpl<0, usize>>;

pub type Tagged_Union_Smi_TrustedObject =
    internal_Tagged_351e1<internal_Union_e13b5<Smi, TrustedObject>, Tagged_Object>;

pub type Tagged_Union_Smi_UncompiledData =
    internal_Tagged_351e1<internal_Union_e13b5<Smi, UncompiledData>, Tagged_Object>;

pub type Tagged_Union_Smi_Undefined = internal_Tagged_351e1<internal_Union_e13b5<Smi, Undefined>, Tagged_Object>;

pub type Tagged_Union_Smi_WasmCapiFunctionData =
    internal_Tagged_351e1<internal_Union_e13b5<Smi, WasmCapiFunctionData>, Tagged_Object>;

pub type Tagged_1cd4 = internal_Tagged_351e1<internal_Union_e13b5<Smi, WasmExportedFunctionData>, Tagged_Object>;

pub type Tagged_Union_Smi_WasmFunctionData =
    internal_Tagged_351e1<internal_Union_e13b5<Smi, WasmFunctionData>, Tagged_Object>;

pub type Tagged_Union_Smi_Weak_FixedArray = internal_Tagged_351e1<Union_Smi_Weak_FixedArray, TaggedImpl<0, usize>>;

pub type Tagged_Union_Smi_WeakArrayList =
    internal_Tagged_351e1<internal_Union_e13b5<Smi, WeakArrayList>, Tagged_Object>;

pub type Tagged_Union_SourceTextModule_TheHole =
    internal_Tagged_351e1<internal_Union_e13b5<SourceTextModule, TheHole>, Tagged_HeapObject>;

pub type Tagged_Union_StackTraceInfo_TheHole =
    internal_Tagged_351e1<internal_Union_e13b5<StackTraceInfo, TheHole>, Tagged_HeapObject>;

pub type Tagged_Union_String__Undefined =
    internal_Tagged_351e1<internal_Union_e13b5<String_, Undefined>, Tagged_HeapObject>;

pub type Tagged_Union_TheHole_JSObject =
    internal_Tagged_351e1<internal_Union_e13b5<TheHole, JSObject>, Tagged_HeapObject>;

pub type Tagged_Union_TheHole_StringSet =
    internal_Tagged_351e1<internal_Union_e13b5<TheHole, StringSet>, Tagged_HeapObject>;

pub type Tagged_Union_TheHole_WeakFixedArray =
    internal_Tagged_351e1<internal_Union_e13b5<TheHole, WeakFixedArray>, Tagged_HeapObject>;

pub type Tagged_a6bc = internal_Tagged_351e1<Union_TransitionArray_Map_Weak_Map, TaggedImpl<0, usize>>;

pub type Tagged_e5ba = internal_Tagged_351e1<
    internal_Union_e13b5<UncompiledDataWithoutPreparseDataWithJob, UncompiledDataWithPreparseData>,
    Tagged_HeapObject,
>;

pub type Tagged_Union_Undefined_AccessCheckInfo =
    internal_Tagged_351e1<internal_Union_e13b5<Undefined, AccessCheckInfo>, Tagged_HeapObject>;

pub type Tagged_Union_Undefined_FixedArray =
    internal_Tagged_351e1<internal_Union_e13b5<Undefined, FixedArray>, Tagged_HeapObject>;

pub type Tagged_Union_Undefined_FixedDoubleArray =
    internal_Tagged_351e1<internal_Union_e13b5<Undefined, FixedDoubleArray>, Tagged_HeapObject>;

pub type Tagged_cc7d = internal_Tagged_351e1<internal_Union_e13b5<Undefined, FunctionTemplateInfo>, Tagged_HeapObject>;

pub type Tagged_Union_Undefined_InterceptorInfo =
    internal_Tagged_351e1<internal_Union_e13b5<Undefined, InterceptorInfo>, Tagged_HeapObject>;

pub type Tagged_Union_Undefined_JSFunction =
    internal_Tagged_351e1<internal_Union_e13b5<Undefined, JSFunction>, Tagged_HeapObject>;

pub type Tagged_Union_Undefined_JSReceiver =
    internal_Tagged_351e1<internal_Union_e13b5<Undefined, JSReceiver>, Tagged_HeapObject>;

pub type Tagged_afe1 = internal_Tagged_351e1<internal_Union_e13b5<Undefined, ObjectTemplateInfo>, Tagged_HeapObject>;

pub type Tagged_Union_Undefined_WeakCell =
    internal_Tagged_351e1<internal_Union_e13b5<Undefined, WeakCell>, Tagged_HeapObject>;

pub type Tagged_Union_WasmCustomMapWrapper_Null =
    internal_Tagged_351e1<internal_Union_e13b5<WasmCustomMapWrapper, Null>, Tagged_HeapObject>;

pub type Tagged_8a87 =
    internal_Tagged_351e1<internal_Union_e13b5<WasmTrustedInstanceData, WasmImportData>, Tagged_HeapObject>;

pub type Tagged_Union_Weak_FixedArray_ByteArray =
    internal_Tagged_351e1<Union_Weak_FixedArray_ByteArray, TaggedImpl<0, usize>>;

pub type Tagged_6c12 = internal_Tagged_351e1<Union_Weak_FixedArray_Weak_ByteArray, TaggedImpl<0, usize>>;

pub type Tagged_Union_WeakArrayList_Undefined =
    internal_Tagged_351e1<internal_Union_e13b5<WeakArrayList, Undefined>, Tagged_HeapObject>;

pub type Tagged_Union_WeakCell_Undefined =
    internal_Tagged_351e1<internal_Union_e13b5<WeakCell, Undefined>, Tagged_HeapObject>;

pub type Tagged_efc8 = internal_Tagged_351e1<internal_Union_e13b5<WeakFixedArray, WeakArrayList>, Tagged_HeapObject>;

impl<T: Copy> internal_Tagged_351e1<T, Tagged_HeapObject> {
    #[inline(always)]
    pub unsafe fn internal_new_2bde7() -> Self {
        Self { base: Tagged_HeapObject::new(), _of: std::marker::PhantomData }
    }

    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn internal_new_T_674_418ab<U: Copy>(other: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_674_75701<U: Copy>(
        other: internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U, Tagged_HeapObject>>,
    ) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_674_03053<U: Copy>(other: internal_Tagged_351e1<U, Tagged_HeapObject>) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_usize_eb8cf(ptr: usize) -> Self {
        Self { base: Tagged_HeapObject::new_usize(ptr), _of: std::marker::PhantomData }
    }
}

impl internal_Tagged_351e1<JSAny, Tagged_Object> {
    #[inline(always)]
    pub unsafe fn internal_new_1607f() -> Self { Self { base: Tagged_Object::new(), _of: std::marker::PhantomData } }
}

impl Tagged_MaybeObject {
    #[inline(always)]
    pub unsafe fn internal_new_50c0a() -> Self {
        Self { base: TaggedImpl::<0, usize>::internal_new_ad9d5(), _of: std::marker::PhantomData }
    }

    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn op_assign_Object(this: *mut Self, other: Tagged_Object) -> *mut Self {
        *this = Self::internal_new_Object_Tagged_Object_674_8c075(other);
        this
    }

    #[inline(always)]
    pub unsafe fn op_assign_Smi(this: *mut Self, other: Tagged_Smi) -> *mut Self {
        *this = Self::internal_new_Tagged_Smi_674_269b3(other);
        this
    }

    #[inline(always)]
    pub unsafe fn op_assign_Weak_HeapObject(this: *mut Self, other: Tagged_Weak_HeapObject) -> *mut Self {
        *this = Self::new_Weak_HeapObject(other);
        this
    }

    #[inline(always)]
    pub unsafe fn new_FieldType(other: internal_Tagged_c3d49<FieldType, Tagged_Object>) -> Self {
        Self { base: TaggedImpl::<0, usize>::new_T(other.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_HeapObject(other: Tagged_HeapObject) -> Self {
        Self { base: TaggedImpl::<0, usize>::new_T(other.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_Object_Tagged_Object_674_8c075(other: Tagged_Object) -> Self {
        Self { base: TaggedImpl::<0, usize>::new_T(other.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_HeapObject(other: Tagged_Weak_HeapObject) -> Self {
        Self { base: TaggedImpl::<0, usize>::new_T(other.base.ptr()), _of: std::marker::PhantomData }
    }

    /// For the very specific MaybeObject case, allow the public constructor.
    #[inline(always)]
    pub unsafe fn internal_new_usize_ac83d(ptr: usize) -> Self {
        Self { base: TaggedImpl::<0, usize>::new_T(ptr), _of: std::marker::PhantomData }
    }
}

impl<T: Copy, U: Copy> internal_Tagged_351e1<internal_Union_e13b5<T, U>, Tagged_HeapObject> {
    #[inline(always)]
    pub unsafe fn internal_op_assign_T_664_43cd3<U_2: Copy>(
        this: *mut Self,
        other: internal_Tagged_c3d49<U_2, Tagged_HeapObject>,
    ) -> *mut Self {
        *this = Self::internal_new_T_674_418ab::<U_2>(other);
        this
    }
}

impl internal_Tagged_351e1<Union_BytecodeArray_0e2d, Tagged_HeapObject> {
    #[inline(always)]
    pub unsafe fn op_assign_6808(this: *mut Self, other: Tagged_5761) -> *mut Self {
        *this = Self::internal_new_T_674_03053::<internal_Union_e13b5<BytecodeArray, InterpreterData>>(other);
        this
    }
}

impl Tagged_JSPrototype {
    #[inline(always)]
    pub unsafe fn op_assign_ReadOnly_Null(this: *mut Self, other: Tagged_ReadOnly_Null) -> *mut Self {
        *this = Self::internal_new_T_674_75701::<Null>(other);
        this
    }
}

impl Tagged_MaybeObject {
    #[inline(always)]
    pub unsafe fn internal_op_assign_T_664_18d5d<U: Copy>(
        this: *mut Self,
        other: internal_Tagged_c3d49<U, Tagged_HeapObject>,
    ) -> *mut Self {
        *this = Self::internal_new_T_674_e6ea9::<U>(other);
        this
    }
}

impl Tagged_Union_Smi_TrustedObject {
    #[inline(always)]
    pub unsafe fn op_assign_232c(this: *mut Self, other: Tagged_5761) -> *mut Self {
        *this = Self::internal_new_T_674_b1c67::<internal_Union_e13b5<BytecodeArray, InterpreterData>>(other);
        this
    }
}

impl<T: Copy> internal_Tagged_351e1<T, TaggedImpl<0, usize>> {
    #[inline(always)]
    pub unsafe fn new_Tagged_ClearedWeakValue(other: Tagged_ClearedWeakValue) -> Self {
        Self { base: TaggedImpl::<0, usize>::new_T(other.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_674_e6ea9<U: Copy>(other: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> Self {
        Self { base: TaggedImpl::<0, usize>::new_T(other.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_674_a92d7<U: Copy>(
        other: internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U, Tagged_HeapObject>>,
    ) -> Self {
        Self { base: TaggedImpl::<0, usize>::new_T(other.base.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_674_249b7<U: Copy>(other: internal_Tagged_91371<Weak<U>>) -> Self {
        Self { base: TaggedImpl::<0, usize>::new_T(other.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_Tagged_Smi_674_269b3(other: Tagged_Smi) -> Self {
        Self { base: TaggedImpl::<0, usize>::new_T(other.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_674_85e65<U: Copy>(other: internal_Tagged_351e1<U, TaggedImpl<0, usize>>) -> Self {
        Self { base: TaggedImpl::<0, usize>::new_T(other.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_674_1eea9<U: Copy>(other: internal_Tagged_351e1<U, Tagged_Object>) -> Self {
        Self { base: TaggedImpl::<0, usize>::new_T(other.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_usize_dcead(ptr: usize) -> Self {
        Self { base: TaggedImpl::<0, usize>::new_T(ptr), _of: std::marker::PhantomData }
    }
}

impl<T: Copy> internal_Tagged_351e1<T, Tagged_Object> {
    #[inline(always)]
    pub unsafe fn internal_new_T_674_ebd87<U: Copy>(other: internal_Tagged_351e1<U, Tagged_Object>) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_674_97d97<U: Copy>(other: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_Tagged_Smi_674_36c61(other: Tagged_Smi) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_674_d916f<U: Copy>(
        other: internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U, Tagged_HeapObject>>,
    ) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_674_b1c67<U: Copy>(other: internal_Tagged_351e1<U, Tagged_HeapObject>) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_usize_380c7(ptr: usize) -> Self {
        Self { base: Tagged_Object::new_usize(ptr), _of: std::marker::PhantomData }
    }
}

impl Tagged_Union_Object_Hole {
    #[inline(always)]
    pub unsafe fn internal_new_Object_Tagged_Object_674_f1b41(other: Tagged_Object) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.ptr()), _of: std::marker::PhantomData }
    }
}

impl Tagged_HeapObjectReference {
    #[inline(always)]
    pub unsafe fn new_HeapObject_HeapObjectReferenceType(
        other: Tagged_HeapObject,
        type_: HeapObjectReferenceType,
    ) -> Self {
        Self {
            base: TaggedImpl::<0, usize>::new_T(if type_ == heap_object_reference_type::WEAK {
                MakeWeak_HeapObject(other).base.ptr()
            } else {
                MakeStrong_HeapObject(other).base.ptr()
            }),
            _of: std::marker::PhantomData,
        }
    }
}

/// Generic Tagged<T> for any T that is a subclass of HeapObject. There are
/// separate Tagged<T> specialaizations for T==Smi and T==Object, so we know that
/// all other Tagged<T> are definitely pointers and not Smis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Tagged_c3d49<T, U> {
    pub base: U,
    pub _of: std::marker::PhantomData<T>,
}

pub type Tagged_CppGCManaged_Duration = internal_Tagged_c3d49<CppGCManaged<Duration>, Tagged_HeapObject>;

pub type Tagged_CppGCManaged_Instant = internal_Tagged_c3d49<CppGCManaged<Instant>, Tagged_HeapObject>;

pub type Tagged_CppGCManaged_PlainDate = internal_Tagged_c3d49<CppGCManaged<PlainDate>, Tagged_HeapObject>;

pub type Tagged_CppGCManaged_PlainDateTime = internal_Tagged_c3d49<CppGCManaged<PlainDateTime>, Tagged_HeapObject>;

pub type Tagged_CppGCManaged_PlainMonthDay = internal_Tagged_c3d49<CppGCManaged<PlainMonthDay>, Tagged_HeapObject>;

pub type Tagged_CppGCManaged_PlainTime = internal_Tagged_c3d49<CppGCManaged<PlainTime>, Tagged_HeapObject>;

pub type Tagged_CppGCManaged_PlainYearMonth = internal_Tagged_c3d49<CppGCManaged<PlainYearMonth>, Tagged_HeapObject>;

pub type Tagged_CppGCManaged_ZonedDateTime = internal_Tagged_c3d49<CppGCManaged<ZonedDateTime>, Tagged_HeapObject>;

#[cfg(feature = "shell")]
pub type Tagged_CppGCManaged_ModuleEmbedderData =
    internal_Tagged_c3d49<CppGCManaged<ModuleEmbedderData>, Tagged_HeapObject>;

#[cfg(feature = "shell")]
pub type Tagged_CppGCManaged_AsyncHooksWrap = internal_Tagged_c3d49<CppGCManaged<AsyncHooksWrap>, Tagged_HeapObject>;

pub type Tagged_CppGCManaged_WasmStreaming = internal_Tagged_c3d49<CppGCManaged<WasmStreaming>, Tagged_HeapObject>;

#[cfg(feature = "shell")]
pub type Tagged_CppGCManaged_Worker = internal_Tagged_c3d49<CppGCManaged<Worker>, Tagged_HeapObject>;

pub type Tagged_CppGCManaged_CodeCacheForTesting =
    internal_Tagged_c3d49<CppGCManaged<CodeCacheForTesting>, Tagged_HeapObject>;

#[cfg(feature = "unittests")]
pub type Tagged_CppGCManaged_DeleteNative = internal_Tagged_c3d49<CppGCManaged<DeleteNative>, Tagged_HeapObject>;

pub type Tagged_CppGCManaged_BackingStore = internal_Tagged_c3d49<CppGCManaged<BackingStore>, Tagged_HeapObject>;

#[cfg(feature = "unittests")]
pub type Tagged_CppGCManaged_DeleteCounter = internal_Tagged_c3d49<CppGCManaged<DeleteCounter>, Tagged_HeapObject>;

pub type Tagged_d84f = internal_Tagged_c3d49<CppGCManaged<DisplayNamesInternal>, Tagged_HeapObject>;

pub type Tagged_99ae = internal_Tagged_c3d49<CppGCManaged<IcuBreakIteratorWithText>, Tagged_HeapObject>;

pub type Tagged_CppGCManaged_PluralRulesInternal =
    internal_Tagged_c3d49<CppGCManaged<PluralRulesInternal>, Tagged_HeapObject>;

pub type Tagged_CppGCManaged_NativeModule = internal_Tagged_c3d49<CppGCManaged<NativeModule>, Tagged_HeapObject>;

#[cfg(feature = "testing")]
pub type Tagged_CppGCManaged_FuncData = internal_Tagged_c3d49<CppGCManaged<FuncData>, Tagged_HeapObject>;

#[cfg(feature = "testing")]
pub type Tagged_CppGCManaged_ManagedData = internal_Tagged_c3d49<CppGCManaged<ManagedData>, Tagged_HeapObject>;

pub type Tagged_99a5 = internal_Tagged_c3d49<Dictionary<GlobalDictionary, GlobalDictionaryShape>, Tagged_HeapObject>;

pub type Tagged_ca7e = internal_Tagged_c3d49<Dictionary<NameDictionary, NameDictionaryShape>, Tagged_HeapObject>;

pub type Tagged_0ec5 = internal_Tagged_c3d49<Dictionary<NumberDictionary, NumberDictionaryShape>, Tagged_HeapObject>;

pub type Tagged_19df =
    internal_Tagged_c3d49<Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape>, Tagged_HeapObject>;

pub type Tagged_318a =
    internal_Tagged_c3d49<Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>, Tagged_HeapObject>;

pub type Tagged_FixedInt32Array = internal_Tagged_c3d49<FixedIntegerArrayBase<i32, ByteArray>, Tagged_HeapObject>;

pub type Tagged_FixedUInt32Array = internal_Tagged_c3d49<FixedIntegerArrayBase<u32, ByteArray>, Tagged_HeapObject>;

pub type Tagged_FixedUInt16Array = internal_Tagged_c3d49<FixedIntegerArrayBase<u16, ByteArray>, Tagged_HeapObject>;

pub type Tagged_Managed_BreakIterator = internal_Tagged_c3d49<Managed<BreakIterator>, Tagged_HeapObject>;

pub type Tagged_Managed_Collator = internal_Tagged_c3d49<Managed<Collator>, Tagged_HeapObject>;

pub type Tagged_Managed_DateIntervalFormat = internal_Tagged_c3d49<Managed<DateIntervalFormat>, Tagged_HeapObject>;

pub type Tagged_Managed_ListFormatter = internal_Tagged_c3d49<Managed<ListFormatter>, Tagged_HeapObject>;

pub type Tagged_Managed_Locale = internal_Tagged_c3d49<Managed<Locale>, Tagged_HeapObject>;

pub type Tagged_2f4e = internal_Tagged_c3d49<Managed<RelativeDateTimeFormatter>, Tagged_HeapObject>;

pub type Tagged_Managed_SimpleDateFormat = internal_Tagged_c3d49<Managed<SimpleDateFormat>, Tagged_HeapObject>;

pub type Tagged_Managed_LocalizedNumberFormatter =
    internal_Tagged_c3d49<Managed<LocalizedNumberFormatter>, Tagged_HeapObject>;

pub type Tagged_9b98 = internal_Tagged_c3d49<Managed<FutexManagedObjectWaitList>, Tagged_HeapObject>;

#[cfg(feature = "unittests")]
pub type Tagged_Managed_WithSharedManagedTag = internal_Tagged_c3d49<Managed<WithSharedManagedTag>, Tagged_HeapObject>;

pub type Tagged_InState_Module_6 = internal_Tagged_c3d49<internal_Module_InState_25c13<Module, 6>, Tagged_HeapObject>;

pub type Tagged_InState_Module_7 = internal_Tagged_c3d49<internal_Module_InState_25c13<Module, 7>, Tagged_HeapObject>;

pub type Tagged_InState_Module_5 = internal_Tagged_c3d49<internal_Module_InState_25c13<Module, 5>, Tagged_HeapObject>;

pub type Tagged_InState_Module_0 = internal_Tagged_c3d49<internal_Module_InState_25c13<Module, 0>, Tagged_HeapObject>;

pub type Tagged_InState_Module_3 = internal_Tagged_c3d49<internal_Module_InState_25c13<Module, 3>, Tagged_HeapObject>;

pub type Tagged_InState_Module_1 = internal_Tagged_c3d49<internal_Module_InState_25c13<Module, 1>, Tagged_HeapObject>;

pub type Tagged_InState_SourceTextModule_6 =
    internal_Tagged_c3d49<internal_Module_InState_25c13<SourceTextModule, 6>, Tagged_HeapObject>;

pub type Tagged_InState_SourceTextModule_7 =
    internal_Tagged_c3d49<internal_Module_InState_25c13<SourceTextModule, 7>, Tagged_HeapObject>;

pub type Tagged_InState_SourceTextModule_4 =
    internal_Tagged_c3d49<internal_Module_InState_25c13<SourceTextModule, 4>, Tagged_HeapObject>;

pub type Tagged_InState_SourceTextModule_5 =
    internal_Tagged_c3d49<internal_Module_InState_25c13<SourceTextModule, 5>, Tagged_HeapObject>;

pub type Tagged_InState_SourceTextModule_3 =
    internal_Tagged_c3d49<internal_Module_InState_25c13<SourceTextModule, 3>, Tagged_HeapObject>;

pub type Tagged_InState_SourceTextModule_2 =
    internal_Tagged_c3d49<internal_Module_InState_25c13<SourceTextModule, 2>, Tagged_HeapObject>;

pub type Tagged_InState_SourceTextModule_1 =
    internal_Tagged_c3d49<internal_Module_InState_25c13<SourceTextModule, 1>, Tagged_HeapObject>;

pub type Tagged_InState_SyntheticModule_6 =
    internal_Tagged_c3d49<internal_Module_InState_25c13<SyntheticModule, 6>, Tagged_HeapObject>;

pub type Tagged_InState_SyntheticModule_4 =
    internal_Tagged_c3d49<internal_Module_InState_25c13<SyntheticModule, 4>, Tagged_HeapObject>;

pub type Tagged_InState_SyntheticModule_3 =
    internal_Tagged_c3d49<internal_Module_InState_25c13<SyntheticModule, 3>, Tagged_HeapObject>;

pub type Tagged_InState_SyntheticModule_1 =
    internal_Tagged_c3d49<internal_Module_InState_25c13<SyntheticModule, 1>, Tagged_HeapObject>;

pub type Tagged_PodArray_State = internal_Tagged_c3d49<PodArray<MathRandom_State>, Tagged_HeapObject>;

pub type Tagged_d1dd = internal_Tagged_c3d49<SmallOrderedHashTableImpl<SmallOrderedHashMap>, Tagged_HeapObject>;

pub type Tagged_4012 = internal_Tagged_c3d49<SmallOrderedHashTableImpl<SmallOrderedHashSet>, Tagged_HeapObject>;

pub type Tagged_69de = internal_Tagged_c3d49<SmallOrderedHashTableImpl<SmallOrderedNameDictionary>, Tagged_HeapObject>;

pub type Tagged_TrustedManaged_BackingStore = internal_Tagged_c3d49<TrustedManaged<BackingStore>, Tagged_HeapObject>;

#[cfg(feature = "unittests")]
pub type Tagged_TrustedManaged_DeleteCounter = internal_Tagged_c3d49<TrustedManaged<DeleteCounter>, Tagged_HeapObject>;

pub type Tagged_7ba8 = internal_Tagged_c3d49<TrustedManaged<WasmDispatchTableData>, Tagged_HeapObject>;

pub type Tagged_TrustedManaged_NativeModule = internal_Tagged_c3d49<TrustedManaged<NativeModule>, Tagged_HeapObject>;

pub type Tagged_TrustedPodArray_InliningPosition =
    internal_Tagged_c3d49<TrustedPodArray<InliningPosition>, Tagged_HeapObject>;

pub type Tagged_TrustedPodArray_WireBytesRef = internal_Tagged_c3d49<TrustedPodArray<WireBytesRef>, Tagged_HeapObject>;

impl<T: Copy> internal_Tagged_c3d49<T, Tagged_HeapObject> {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new(), _of: std::marker::PhantomData } }

    /// Allow implicit conversion from const T* to Tagged<T>.
    /// TODO(leszeks): Make this more const-correct.
    /// TODO(leszeks): Consider making this an explicit conversion.
    /// NOLINTNEXTLINE
    #[inline(always)]
    pub unsafe fn new_T(ptr: *const T) -> Self {
        Self {
            base: Tagged_HeapObject::new_usize((ptr as usize).wrapping_add(kHeapObjectTag as usize)),
            _of: std::marker::PhantomData,
        }
    }

    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn internal_op_assign_T_758_80109<U: Copy>(
        this: *mut Self,
        other: internal_Tagged_c3d49<U, Tagged_HeapObject>,
    ) -> *mut Self {
        *this = Self::internal_new_T_768_2b277::<U>(other);
        this
    }

    #[inline(always)]
    pub unsafe fn internal_op_assign_T_758_6858d<U: Copy>(
        this: *mut Self,
        other: internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U, Tagged_HeapObject>>,
    ) -> *mut Self {
        *this = Self::internal_new_T_768_ad19d::<U>(other);
        this
    }

    #[inline(always)]
    pub unsafe fn internal_op_assign_T_758_32ee9<U: Copy>(
        this: *mut Self,
        other: internal_Tagged_351e1<U, Tagged_HeapObject>,
    ) -> *mut Self {
        *this = Self::internal_new_T_768_847ed::<U>(other);
        this
    }

    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn internal_new_T_768_ad19d<U: Copy>(
        other: internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U, Tagged_HeapObject>>,
    ) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_768_2b277<U: Copy>(other: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> Self {
        Self { base: other.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_768_847ed<U: Copy>(other: internal_Tagged_351e1<U, Tagged_HeapObject>) -> Self {
        Self { base: other.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn op_deref(self) -> *mut T { self.ToRawPtr() }

    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut T { self.ToRawPtr() }

    #[inline(always)]
    pub unsafe fn internal_new_usize_70aa1(ptr: usize) -> Self {
        Self { base: Tagged_HeapObject::new_usize(ptr), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut T {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut T
    }
}

impl internal_Tagged_c3d49<FieldType, Tagged_Object> {
    #[inline(always)]
    pub unsafe fn internal_new_usize_4fbfc(ptr: usize) -> Self {
        Self { base: Tagged_Object::new_usize(ptr), _of: std::marker::PhantomData }
    }
}

/// Specialized Tagged<T> for read-only references to T, which are known to be
/// subclasses of HeapObject in ReadOnlySpace.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Tagged_c7fbf<T, U> {
    pub base: U,
    pub _of: std::marker::PhantomData<T>,
}

pub type Tagged_ReadOnly_ArgumentsMarker =
    internal_Tagged_c7fbf<ReadOnly<ArgumentsMarker>, internal_Tagged_c3d49<ArgumentsMarker, Tagged_HeapObject>>;

pub type Tagged_eaed = internal_Tagged_c7fbf<
    ReadOnly<ArrayBoilerplateDescription>,
    internal_Tagged_c3d49<ArrayBoilerplateDescription, Tagged_HeapObject>,
>;

pub type Tagged_ReadOnly_ArrayList =
    internal_Tagged_c7fbf<ReadOnly<ArrayList>, internal_Tagged_c3d49<ArrayList, Tagged_HeapObject>>;

pub type Tagged_1340 = internal_Tagged_c7fbf<
    ReadOnly<BasicBlockCountersMarker>,
    internal_Tagged_c3d49<BasicBlockCountersMarker, Tagged_HeapObject>,
>;

pub type Tagged_ReadOnly_Boolean =
    internal_Tagged_c7fbf<ReadOnly<Boolean>, internal_Tagged_c3d49<Boolean, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_ByteArray =
    internal_Tagged_c7fbf<ReadOnly<ByteArray>, internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_Cell = internal_Tagged_c7fbf<ReadOnly<Cell>, internal_Tagged_c3d49<Cell, Tagged_HeapObject>>;

pub type Tagged_ad52 = internal_Tagged_c7fbf<
    ReadOnly<ClosureFeedbackCellArray>,
    internal_Tagged_c3d49<ClosureFeedbackCellArray, Tagged_HeapObject>,
>;

pub type Tagged_ReadOnly_ContextCell =
    internal_Tagged_c7fbf<ReadOnly<ContextCell>, internal_Tagged_c3d49<ContextCell, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_DescriptorArray =
    internal_Tagged_c7fbf<ReadOnly<DescriptorArray>, internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_EnumCache =
    internal_Tagged_c7fbf<ReadOnly<EnumCache>, internal_Tagged_c3d49<EnumCache, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_ExceptionHole =
    internal_Tagged_c7fbf<ReadOnly<ExceptionHole>, internal_Tagged_c3d49<ExceptionHole, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_False =
    internal_Tagged_c7fbf<ReadOnly<False>, internal_Tagged_c3d49<False, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_FeedbackCell =
    internal_Tagged_c7fbf<ReadOnly<FeedbackCell>, internal_Tagged_c3d49<FeedbackCell, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_FeedbackMetadata =
    internal_Tagged_c7fbf<ReadOnly<FeedbackMetadata>, internal_Tagged_c3d49<FeedbackMetadata, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_FixedArray =
    internal_Tagged_c7fbf<ReadOnly<FixedArray>, internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_HashSeedWrapper =
    internal_Tagged_c7fbf<ReadOnly<HashSeedWrapper>, internal_Tagged_c3d49<HashSeedWrapper, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_HashTableHole =
    internal_Tagged_c7fbf<ReadOnly<HashTableHole>, internal_Tagged_c3d49<HashTableHole, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_HeapNumber =
    internal_Tagged_c7fbf<ReadOnly<HeapNumber>, internal_Tagged_c3d49<HeapNumber, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_HeapObject = internal_Tagged_c7fbf<ReadOnly<HeapObject>, Tagged_HeapObject>;

pub type Tagged_ReadOnly_InterceptorInfo =
    internal_Tagged_c7fbf<ReadOnly<InterceptorInfo>, internal_Tagged_c3d49<InterceptorInfo, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_InternalizedString =
    internal_Tagged_c7fbf<ReadOnly<InternalizedString>, internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_Map = internal_Tagged_c7fbf<ReadOnly<Map>, internal_Tagged_c3d49<Map, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_NameDictionary =
    internal_Tagged_c7fbf<ReadOnly<NameDictionary>, internal_Tagged_c3d49<NameDictionary, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_Null = internal_Tagged_c7fbf<ReadOnly<Null>, internal_Tagged_c3d49<Null, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_NumberDictionary =
    internal_Tagged_c7fbf<ReadOnly<NumberDictionary>, internal_Tagged_c3d49<NumberDictionary, Tagged_HeapObject>>;

pub type Tagged_ba1b = internal_Tagged_c7fbf<
    ReadOnly<ObjectBoilerplateDescription>,
    internal_Tagged_c3d49<ObjectBoilerplateDescription, Tagged_HeapObject>,
>;

pub type Tagged_ReadOnly_OptimizedOut =
    internal_Tagged_c7fbf<ReadOnly<OptimizedOut>, internal_Tagged_c3d49<OptimizedOut, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_OrderedHashMap =
    internal_Tagged_c7fbf<ReadOnly<OrderedHashMap>, internal_Tagged_c3d49<OrderedHashMap, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_OrderedHashSet =
    internal_Tagged_c7fbf<ReadOnly<OrderedHashSet>, internal_Tagged_c3d49<OrderedHashSet, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_OrderedNameDictionary = internal_Tagged_c7fbf<
    ReadOnly<OrderedNameDictionary>,
    internal_Tagged_c3d49<OrderedNameDictionary, Tagged_HeapObject>,
>;

pub type Tagged_ReadOnly_PromiseHole =
    internal_Tagged_c7fbf<ReadOnly<PromiseHole>, internal_Tagged_c3d49<PromiseHole, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_PropertyArray =
    internal_Tagged_c7fbf<ReadOnly<PropertyArray>, internal_Tagged_c3d49<PropertyArray, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_PropertyCellHole =
    internal_Tagged_c7fbf<ReadOnly<PropertyCellHole>, internal_Tagged_c3d49<PropertyCellHole, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_RegisteredSymbolTable = internal_Tagged_c7fbf<
    ReadOnly<RegisteredSymbolTable>,
    internal_Tagged_c3d49<RegisteredSymbolTable, Tagged_HeapObject>,
>;

pub type Tagged_ReadOnly_ScopeInfo =
    internal_Tagged_c7fbf<ReadOnly<ScopeInfo>, internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_SelfReferenceMarker =
    internal_Tagged_c7fbf<ReadOnly<SelfReferenceMarker>, internal_Tagged_c3d49<SelfReferenceMarker, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_StaleRegister =
    internal_Tagged_c7fbf<ReadOnly<StaleRegister>, internal_Tagged_c3d49<StaleRegister, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_String_ =
    internal_Tagged_c7fbf<ReadOnly<String_>, internal_Tagged_c3d49<String_, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_SwissNameDictionary =
    internal_Tagged_c7fbf<ReadOnly<SwissNameDictionary>, internal_Tagged_c3d49<SwissNameDictionary, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_Symbol =
    internal_Tagged_c7fbf<ReadOnly<Symbol>, internal_Tagged_c3d49<Symbol, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_TdzHole =
    internal_Tagged_c7fbf<ReadOnly<TdzHole>, internal_Tagged_c3d49<TdzHole, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_TerminationException = internal_Tagged_c7fbf<
    ReadOnly<TerminationException>,
    internal_Tagged_c3d49<TerminationException, Tagged_HeapObject>,
>;

pub type Tagged_ReadOnly_TheHole =
    internal_Tagged_c7fbf<ReadOnly<TheHole>, internal_Tagged_c3d49<TheHole, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_True = internal_Tagged_c7fbf<ReadOnly<True>, internal_Tagged_c3d49<True, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_Undefined =
    internal_Tagged_c7fbf<ReadOnly<Undefined>, internal_Tagged_c3d49<Undefined, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_UninitializedHole =
    internal_Tagged_c7fbf<ReadOnly<UninitializedHole>, internal_Tagged_c3d49<UninitializedHole, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_WasmNull =
    internal_Tagged_c7fbf<ReadOnly<WasmNull>, internal_Tagged_c3d49<WasmNull, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_WeakArrayList =
    internal_Tagged_c7fbf<ReadOnly<WeakArrayList>, internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>>;

pub type Tagged_ReadOnly_WeakFixedArray =
    internal_Tagged_c7fbf<ReadOnly<WeakFixedArray>, internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject>>;

impl Tagged_ReadOnly_Boolean {
    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn internal_new_T_824_9c2c7<T: Copy>(
        other: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> Self {
        Self {
            base: internal_Tagged_c3d49::<Boolean, Tagged_HeapObject>::internal_new_T_768_ad19d::<T>(other),
            _of: std::marker::PhantomData,
        }
    }
}

impl Tagged_ReadOnly_HeapObject {
    #[inline(always)]
    pub unsafe fn internal_new_T_824_fd7ab<T: Copy>(
        other: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }
}

impl<T: Copy> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    #[inline(always)]
    pub unsafe fn internal_new_usize_44dd9(ptr: usize) -> Self {
        Self {
            base: internal_Tagged_c3d49::<T, Tagged_HeapObject>::internal_new_usize_70aa1(ptr),
            _of: std::marker::PhantomData,
        }
    }
}

/// Specialized Tagged<T> for cleared weak values. This is only used, in
/// practice, for conversions from Tagged<ClearedWeakValue> to a
/// Tagged<MaybeWeak<T>>, where subtyping rules mean that this works for
/// aribitrary T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ClearedWeakValue {
    pub base: TaggedImpl<0, usize>,
}

impl Tagged_ClearedWeakValue {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: TaggedImpl::<0, usize>::new_T(ptr) } }
}

/// Specialized Tagged<T> for weak references to T, which are known to be
/// subclasses of HeapObject (Smis can't be weak).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Tagged_91371<T> {
    pub base: Tagged_Weak_HeapObject,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> internal_Tagged_91371<Weak<T>> {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self {
        Self { base: Tagged_Weak_HeapObject::new(ptr), _of: std::marker::PhantomData }
    }
}

/// Convert a reference to T into a definitely weak reference to T.
#[inline]
pub unsafe fn MakeWeak<T: Copy>(value: internal_Tagged_c3d49<T, Tagged_HeapObject>) -> internal_Tagged_91371<Weak<T>> {
    internal_Tagged_91371::<Weak<T>>::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_HeapObject(value: Tagged_HeapObject) -> Tagged_Weak_HeapObject {
    Tagged_Weak_HeapObject::new(value.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_ReadOnly_Null(value: Tagged_ReadOnly_Null) -> internal_Tagged_91371<Weak<Null>> {
    internal_Tagged_91371::<Weak<Null>>::new(value.base.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_HeapObjectReference(value: Tagged_HeapObjectReference) -> Tagged_Weak_HeapObject {
    Tagged_Weak_HeapObject::new(value.base.ptr() | kWeakHeapObjectTag as usize)
}

/// Convert a Smi or reference to T into a Smi or weak reference to T.
#[inline]
pub unsafe fn MakeWeakOrSmi_Object(value: Tagged_Object) -> Tagged_MaybeObject {
    if value.base.internal_IsSmi_const_be119() {
        return Tagged_MaybeObject::internal_new_usize_ac83d(value.base.ptr());
    }
    Tagged_MaybeObject::internal_new_usize_ac83d(value.base.ptr() | kWeakHeapObjectTag as usize)
}

/// Convert a (maybe) weak reference to T into a strong reference to T.
#[inline]
pub unsafe fn MakeStrong_HeapObject(value: Tagged_HeapObject) -> Tagged_HeapObject {
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    Tagged_HeapObject::new_usize(value.base.ptr() & (!kWeakHeapObjectTag | kHeapObjectTag) as usize)
}

#[inline]
pub unsafe fn MakeStrong_HeapObjectReference(value: Tagged_HeapObjectReference) -> Tagged_HeapObject {
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    Tagged_HeapObject::new_usize(value.base.ptr() & (!kWeakHeapObjectTag | kHeapObjectTag) as usize)
}

#[inline]
pub unsafe fn MakeStrong<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    internal_Tagged_c3d49::<T, Tagged_HeapObject>::internal_new_usize_70aa1(
        value.base.base.ptr() & (!kWeakHeapObjectTag | kHeapObjectTag) as usize,
    )
}
