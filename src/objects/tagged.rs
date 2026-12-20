// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged.h

use crate::experimental::redline::fast::scope;
use crate::include::v8_local_handle;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, Internals, NULL_ADDRESS, SMI_TAG_SIZE, WEAK_HEAP_OBJECT_TAG};
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::tagged_impl;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessCheckInfo, InterceptorInfo};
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
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, TaggedArrayBase, TrustedFixedArray, WeakArrayList, WeakFixedArray,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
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
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::AsyncGeneratorRequest;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_temporal_objects::JSTemporalZonedDateTime;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, WeakCell};
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, PrototypeSharedClosureInfo,
};
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::map::Map;
use crate::src::objects::module::{JSModuleNamespace, Module, ModuleInState, ModuleStatus};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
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
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::string_set::StringSet;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::{FunctionTemplateInfo, FunctionTemplateRareData, ObjectTemplateInfo};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{
    Union, UnionByteArrayFixedArrayWeak, UnionByteArrayWeakFixedArray, UnionByteArrayWeakFixedArrayReadOnly,
    UnionByteArrayWeakFixedArrayWeak, UnionCell, UnionFixedArrayWeakFixedArray, UnionFixedArrayWeakSmi,
    UnionHeapNumberMap, UnionHeapObject, UnionHeapObjectWeakHeapObject, UnionMapSmi, UnionMapTransitionArray,
    UnionMapTransitionArray_2, UnionMapWeak, UnionTrustedObject,
};
use crate::src::wasm::wasm_objects::{
    WasmCapiFunctionData, WasmCustomMapWrapper, WasmExportedFunctionData, WasmFunctionData, WasmImportData, WasmNull,
    WasmStruct, WasmTrustedInstanceData,
};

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
pub struct TaggedObject {
    pub base: TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
}

impl TaggedObject {
    /// Allow Tagged<Object> to be created from any address.
    #[inline(always)]
    pub unsafe fn with_o(o: usize) -> Self {
        Self { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::with_ptr(o) }
    }

    /// Allow explicit uninitialized initialization.
    /// TODO(leszeks): Consider zapping this instead, since it's odd that
    /// Tagged<Object> implicitly initialises to Smi::zero().
    #[inline(always)]
    pub unsafe fn new() -> Self {
        Self { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::with_ptr(NULL_ADDRESS) }
    }

    /// Allow implicit conversion from const HeapObject* to Tagged<Object>.
    /// TODO(leszeks): Make this more const-correct.
    /// TODO(leszeks): Consider making this an explicit conversion.
    /// NOLINTNEXTLINE
    #[inline(always)]
    pub unsafe fn from_heap_object(ptr: *const HeapObject) -> Self {
        Self::with_o((ptr as usize).wrapping_add(HEAP_OBJECT_TAG as usize))
    }

    /// Implicit conversion for subclasses -- all classes are subclasses of Object,
    /// so allow all tagged pointers.
    /// NOLINTNEXTLINE
    #[inline(always)]
    pub unsafe fn from_tagged_impl(other: TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>) -> Self {
        Self { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::with_ptr(other.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn assign(
        this: *mut Self,
        other: TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
    ) -> *mut Self {
        *this = Self::from_tagged_impl(other);
        this
    }
}

impl tagged_impl::New<usize> for TaggedObject {
    #[inline(always)]
    unsafe fn new(o: usize) -> Self { TaggedObject::with_o(o) }
}

impl scope::New for TaggedObject {
    #[inline(always)]
    unsafe fn new() -> Self { TaggedObject::new() }
}

/// Specialization for Smi disallowing any implicit creation or access via ->,
/// but offering instead a cast from Object and an int32_t value() method.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedSmi {
    pub base: TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
}

impl TaggedSmi {
    #[inline(always)]
    pub unsafe fn new() -> Self {
        Self { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::new_2() }
    }

    #[inline(always)]
    pub unsafe fn with_ptr(ptr: usize) -> Self {
        Self { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::with_ptr(ptr) }
    }

    #[inline(always)]
    pub unsafe fn value(self) -> i32 { Internals::smi_value(self.base.ptr()) }
}

impl scope::New for TaggedSmi {
    #[inline(always)]
    unsafe fn new() -> Self { TaggedSmi::new() }
}

impl tagged_impl::New<usize> for TaggedSmi {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { TaggedSmi::with_ptr(ptr) }
}

/// Specialization for TaggedIndex disallowing any implicit creation or access
/// via ->, but offering instead a cast from Object and an intptr_t value()
/// method.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedTaggedIndex {
    pub base: TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
}

impl TaggedTaggedIndex {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self {
        Self { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::with_ptr(ptr) }
    }

    /// Returns the integer value.
    #[inline(always)]
    pub unsafe fn value(self) -> isize {
        // Truncate and shift down (requires >> to be sign extending).
        self.base.ptr() as isize >> SMI_TAG_SIZE
    }
}

impl tagged_impl::New<usize> for TaggedTaggedIndex {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { TaggedTaggedIndex::new(ptr) }
}

/// Specialization for HeapObject, to group together functions shared between all
/// HeapObjects
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedHeapObject {
    pub base: TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
}

impl TaggedHeapObject {
    #[inline(always)]
    pub unsafe fn new() -> Self {
        Self { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::new_2() }
    }

    /// Allow implicit conversion from const HeapObject* to
    /// Tagged<HeapObject>.
    /// TODO(leszeks): Make this more const-correct.
    /// TODO(leszeks): Consider making this an explicit conversion.
    /// NOLINTNEXTLINE
    #[inline(always)]
    pub unsafe fn from_heap_object(ptr: *const HeapObject) -> Self {
        Self::with_ptr((ptr as usize).wrapping_add(HEAP_OBJECT_TAG as usize))
    }

    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.base.ptr() as u32 == NULL_ADDRESS as u32 }

    #[inline(always)]
    pub unsafe fn is_heap_object(self) -> bool { !self.is_null() }

    #[inline]
    pub unsafe fn address(self) -> usize { self.base.ptr().wrapping_sub(HEAP_OBJECT_TAG as usize) }

    #[inline(always)]
    pub unsafe fn with_ptr(ptr: usize) -> Self {
        Self { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::with_ptr(ptr) }
    }
}

impl scope::New for TaggedHeapObject {
    #[inline(always)]
    unsafe fn new() -> Self { TaggedHeapObject::new() }
}

pub trait New<T>: Sized {
    unsafe fn new(ptr: *const T) -> Self;
}

impl New<HeapObject> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn new(ptr: *const HeapObject) -> Self { TaggedHeapObject::from_heap_object(ptr) }
}

impl tagged_impl::New<usize> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { TaggedHeapObject::with_ptr(ptr) }
}

/// Specialization for Weak<HeapObject>, to group together functions shared
/// between all HeapObjects
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedHeapObjectWeak {
    pub base: TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
}

impl TaggedHeapObjectWeak {
    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn new<T: Copy>(other: TaggedWeak<Weak<T>>) -> Self {
        Self { base: TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::with_ptr(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn is_smi(self) -> bool { false }

    #[inline(always)]
    pub unsafe fn from_usize(ptr: usize) -> Self {
        Self { base: TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::with_ptr(ptr) }
    }
}

#[cfg(feature = "unittests")]
impl v8_local_handle::New<TaggedClearedWeakValue, ClearedWeakValue> for TaggedHeapObjectWeak {
    #[inline(always)]
    unsafe fn new(other: TaggedClearedWeakValue) -> Self { TaggedHeapObjectWeak::from_cleared_weak_value(other) }
}

impl<T: Copy> v8_local_handle::New<TaggedWeak<Weak<T>>, Weak<T>> for TaggedHeapObjectWeak {
    #[inline(always)]
    unsafe fn new(other: TaggedWeak<Weak<T>>) -> Self { TaggedHeapObjectWeak::new::<T>(other) }
}

impl tagged_impl::New<usize> for TaggedHeapObjectWeak {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { TaggedHeapObjectWeak::from_usize(ptr) }
}

/// Generic Tagged<T> for Unions. This doesn't allow direct access to the object,
/// aside from casting.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedUnion<T, U = TaggedHeapObject> {
    pub base: U,
    pub _of: std::marker::PhantomData<T>,
}

pub type TaggedArrayListUnion = TaggedUnion<Union<ArrayList, Undefined>>;

pub type TaggedAsyncGeneratorRequest = TaggedUnion<Union<AsyncGeneratorRequest, Undefined>>;

pub type TaggedByteArrayUnion = TaggedUnion<Union<ByteArray, FixedArray>>;

pub type TaggedBytecodeArray = TaggedUnion<Union<BytecodeArray, InterpreterData>>;

pub type TaggedCellUnion = TaggedUnion<Union<Cell, Undefined>>;

pub type TaggedCode = TaggedUnion<Union<Code, BytecodeArray>>;

pub type TaggedCoverageInfo = TaggedUnion<Union<CoverageInfo, Undefined>>;

pub type TaggedDependentCode = TaggedUnion<Union<DependentCode, Map>>;

pub type TaggedDescriptorArrayUnion = TaggedUnion<Union<DescriptorArray, WasmStruct>>;

pub type TaggedExceptionHoleUnion = TaggedUnion<Union<ExceptionHole, String>>;

pub type TaggedFixedArrayUnionByteArray = TaggedUnion<Union<FixedArray, ByteArray>>;

pub type TaggedFixedArrayUnionNumberDictionary = TaggedUnion<Union<FixedArray, NumberDictionary>>;

pub type TaggedFixedArrayUnionByteArrayWeak =
    TaggedUnion<UnionByteArrayWeakFixedArray, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedFixedArrayUnionFixedArray =
    TaggedUnion<UnionFixedArrayWeakFixedArray, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedFunctionTemplateInfoNull = TaggedUnion<Union<FunctionTemplateInfo, Null>>;

pub type TaggedFunctionTemplateInfoUndefined = TaggedUnion<Union<FunctionTemplateInfo, Undefined>>;

pub type TaggedFunctionTemplateRareData = TaggedUnion<Union<FunctionTemplateRareData, Undefined>>;

pub type TaggedHeapNumberUnion = TaggedUnion<Union<HeapNumber, UninitializedHeapNumber>>;

pub type TaggedHeapObjectReference =
    TaggedUnion<UnionHeapObjectWeakHeapObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedJSArrayBuffer = TaggedUnion<Union<JSArrayBuffer, Undefined>>;

pub type TaggedJSFinalizationRegistry = TaggedUnion<Union<JSFinalizationRegistry, Undefined>>;

pub type TaggedJSFunctionSmi = TaggedUnion<Union<JSFunction, Smi>, TaggedObject>;

pub type TaggedJSFunctionUndefined = TaggedUnion<Union<JSFunction, Undefined>>;

pub type TaggedJSModuleNamespace = TaggedUnion<Union<JSModuleNamespace, Undefined>>;

pub type TaggedJSObjectJSProxy = TaggedUnion<Union<JSObject, JSProxy>>;

pub type TaggedJSObjectTheHole = TaggedUnion<Union<JSObject, TheHole>>;

pub type TaggedJSObjectOrUndefined = TaggedUnion<Union<JSObject, Undefined>>;

pub type TaggedJSPromise = TaggedUnion<Union<JSPromise, Undefined>>;

pub type TaggedJSPrototype = TaggedUnion<Union<JSReceiver, Null>>;

pub type TaggedJSReceiver = TaggedUnion<Union<JSReceiver, Undefined>>;

pub type TaggedJSTemporalZonedDateTime = TaggedUnion<Union<JSTemporalZonedDateTime, Null>>;

pub type TaggedMapUnion = TaggedUnion<Union<Map, PropertyCell>>;

pub type TaggedNameSmi = TaggedUnion<Union<Name, Smi>, TaggedObject>;

pub type TaggedNameUndefined = TaggedUnion<Union<Name, Undefined>>;

pub type TaggedNullUnion = TaggedUnion<UnionMapWeak, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedObjectUnion = TaggedUnion<Union<Object, Hole>, TaggedObject>;

pub type TaggedPrototypeSharedClosureInfo = TaggedUnion<Union<PrototypeSharedClosureInfo, Undefined>>;

pub type TaggedFixedArrayReadOnlyUnion =
    TaggedUnion<UnionByteArrayWeakFixedArrayReadOnly, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedScopeInfoUnionTheHole = TaggedUnion<Union<ScopeInfo, TheHole>>;

pub type TaggedScopeInfoUnionUndefined = TaggedUnion<Union<ScopeInfo, Undefined>>;

pub type TaggedSharedFunctionInfoScript = TaggedUnion<Union<SharedFunctionInfo, Script>>;

pub type TaggedSharedFunctionInfoUndefined = TaggedUnion<Union<SharedFunctionInfo, Undefined>>;

pub type TaggedSmiUnionAllocationSite = TaggedUnion<Union<Smi, AllocationSite>, TaggedObject>;

pub type TaggedSmiUnionByteArray = TaggedUnion<Union<Smi, ByteArray>, TaggedObject>;

pub type TaggedSmiUnionBytecodeArray = TaggedUnion<Union<Smi, BytecodeArray>, TaggedObject>;

pub type TaggedSmiUnionCellJSArrayBufferView =
    TaggedUnion<UnionCell, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedSmiUnionCell = TaggedUnion<Union<Smi, Cell>, TaggedObject>;

pub type TaggedSmiUnionCode = TaggedUnion<Union<Smi, Code>, TaggedObject>;

pub type TaggedSmiUnionCppGCManagedBase = TaggedUnion<Union<Smi, CppGCManagedBase>, TaggedObject>;

pub type TaggedSmiUnionFixedArray = TaggedUnion<Union<Smi, FixedArray>, TaggedObject>;

pub type TaggedSmiUnionForeign = TaggedUnion<Union<Smi, Foreign>, TaggedObject>;

pub type TaggedSmiUnionHeapNumber =
    TaggedUnion<UnionHeapNumberMap, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedNumber = TaggedUnion<Union<Smi, HeapNumber>, TaggedObject>;

pub type TaggedMaybeObject = TaggedUnion<UnionHeapObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedSmiUnionHole = TaggedUnion<Union<Smi, Hole>, TaggedObject>;

pub type TaggedSmiUnionJSFunction = TaggedUnion<Union<Smi, JSFunction>, TaggedObject>;

pub type TaggedSmiUnionJSObject = TaggedUnion<Union<Smi, JSObject>, TaggedObject>;

pub type TaggedSmiUnionLoadHandler = TaggedUnion<Union<Smi, LoadHandler>, TaggedObject>;

pub type TaggedSmiUnionMapTransitionArray =
    TaggedUnion<UnionMapTransitionArray, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedSmiUnionMapMap = TaggedUnion<UnionMapSmi, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedSmiUnionMap = TaggedUnion<Union<Smi, Map>, TaggedObject>;

pub type TaggedSmiUnionPromiseReaction = TaggedUnion<Union<Smi, PromiseReaction>, TaggedObject>;

pub type TaggedSmiUnionSharedFunctionInfo = TaggedUnion<Union<Smi, SharedFunctionInfo>, TaggedObject>;

pub type TaggedSmiUnionSharedFunctionInfoWrapper = TaggedUnion<Union<Smi, SharedFunctionInfoWrapper>, TaggedObject>;

pub type TaggedSmiUnionString = TaggedUnion<Union<Smi, String>, TaggedObject>;

pub type TaggedSmiUnionTrustedByteArray = TaggedUnion<Union<Smi, TrustedByteArray>, TaggedObject>;

pub type TaggedSmiUnionTrustedFixedArray = TaggedUnion<Union<Smi, TrustedFixedArray>, TaggedObject>;

pub type TaggedSmiUnionTrustedObjectTrustedObject =
    TaggedUnion<UnionTrustedObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedSmiUnionTrustedObject = TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>;

pub type TaggedSmiUnionUncompiledData = TaggedUnion<Union<Smi, UncompiledData>, TaggedObject>;

pub type TaggedSmiUnionUndefined = TaggedUnion<Union<Smi, Undefined>, TaggedObject>;

pub type TaggedSmiUnionWasmCapiFunctionData = TaggedUnion<Union<Smi, WasmCapiFunctionData>, TaggedObject>;

pub type TaggedSmiUnionWasmExportedFunctionData = TaggedUnion<Union<Smi, WasmExportedFunctionData>, TaggedObject>;

pub type TaggedSmiUnionWasmFunctionData = TaggedUnion<Union<Smi, WasmFunctionData>, TaggedObject>;

pub type TaggedSmiUnionFixedArrayWeak =
    TaggedUnion<UnionFixedArrayWeakSmi, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedSmiUnionWeakArrayList = TaggedUnion<Union<Smi, WeakArrayList>, TaggedObject>;

pub type TaggedSourceTextModuleUnion = TaggedUnion<Union<SourceTextModule, TheHole>>;

pub type TaggedStackTraceInfo = TaggedUnion<Union<StackTraceInfo, TheHole>>;

pub type TaggedStringUnion = TaggedUnion<Union<String, Undefined>>;

pub type TaggedTheHoleUnionJSObject = TaggedUnion<Union<TheHole, JSObject>>;

pub type TaggedTheHoleUnionStringSet = TaggedUnion<Union<TheHole, StringSet>>;

pub type TaggedTheHoleUnionWeakFixedArray = TaggedUnion<Union<TheHole, WeakFixedArray>>;

pub type TaggedTransitionArray =
    TaggedUnion<UnionMapTransitionArray_2, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedUncompiledDataWithoutPreparseDataWithJob =
    TaggedUnion<Union<UncompiledDataWithoutPreparseDataWithJob, UncompiledDataWithPreparseData>>;

pub type TaggedUndefinedUnionAccessCheckInfo = TaggedUnion<Union<Undefined, AccessCheckInfo>>;

pub type TaggedUndefinedUnionFixedArray = TaggedUnion<Union<Undefined, FixedArray>>;

pub type TaggedUndefinedUnionFixedDoubleArray = TaggedUnion<Union<Undefined, FixedDoubleArray>>;

pub type TaggedUndefinedUnionFunctionTemplateInfo = TaggedUnion<Union<Undefined, FunctionTemplateInfo>>;

pub type TaggedUndefinedUnionInterceptorInfo = TaggedUnion<Union<Undefined, InterceptorInfo>>;

pub type TaggedUndefinedUnionJSFunction = TaggedUnion<Union<Undefined, JSFunction>>;

pub type TaggedUndefinedUnionJSReceiver = TaggedUnion<Union<Undefined, JSReceiver>>;

pub type TaggedUndefinedUnionObjectTemplateInfo = TaggedUnion<Union<Undefined, ObjectTemplateInfo>>;

pub type TaggedUndefinedUnionWeakCell = TaggedUnion<Union<Undefined, WeakCell>>;

pub type TaggedWasmCustomMapWrapper = TaggedUnion<Union<WasmCustomMapWrapper, Null>>;

pub type TaggedWasmTrustedInstanceData = TaggedUnion<Union<WasmTrustedInstanceData, WasmImportData>>;

pub type TaggedFixedArrayWeakUnionByteArray =
    TaggedUnion<UnionByteArrayFixedArrayWeak, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedFixedArrayWeakUnionByteArrayWeak =
    TaggedUnion<UnionByteArrayWeakFixedArrayWeak, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedWeakArrayListUnion = TaggedUnion<Union<WeakArrayList, Undefined>>;

pub type TaggedWeakCell = TaggedUnion<Union<WeakCell, Undefined>>;

pub type TaggedWeakFixedArrayUnion = TaggedUnion<Union<WeakFixedArray, WeakArrayList>>;

impl<T: Copy, U: Copy> TaggedUnion<T, U> {
    #[inline(always)]
    pub unsafe fn new() -> Self
    where
        U: scope::New,
    {
        Self { base: <U as scope::New>::new(), _of: std::marker::PhantomData }
    }

    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn assign<V: Copy, U_2: Copy>(this: *mut Self, other: V) -> *mut Self
    where
        Self: v8_local_handle::New<V, U_2>,
    {
        *this = <Self as v8_local_handle::New<V, U_2>>::new(other);
        this
    }

    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn from_tagged<U_2: Copy>(other: Tagged<U_2>) -> Self
    where
        U: tagged_impl::New<usize>,
    {
        Self { base: <U as tagged_impl::New<usize>>::new(other.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_read_only<V: Copy>(other: TaggedReadOnly<ReadOnly<V>, Tagged<V>>) -> Self
    where
        U: tagged_impl::New<usize>,
    {
        Self { base: <U as tagged_impl::New<usize>>::new(other.base.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_union<U_2: Copy>(other: TaggedUnion<U_2>) -> Self
    where
        U: tagged_impl::New<usize>,
    {
        Self { base: <U as tagged_impl::New<usize>>::new(other.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_union_2<U_2: Copy>(other: TaggedUnion<U_2, TaggedObject>) -> Self
    where
        U: tagged_impl::New<usize>,
    {
        Self { base: <U as tagged_impl::New<usize>>::new(other.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_object(other: TaggedObject) -> Self
    where
        U: tagged_impl::New<usize>,
    {
        Self { base: <U as tagged_impl::New<usize>>::new(other.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_smi(other: TaggedSmi) -> Self
    where
        U: tagged_impl::New<usize>,
    {
        Self { base: <U as tagged_impl::New<usize>>::new(other.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_ptr_2(ptr: usize) -> Self
    where
        U: tagged_impl::New<usize>,
    {
        Self { base: <U as tagged_impl::New<usize>>::new(ptr), _of: std::marker::PhantomData }
    }
}

impl<T: Copy> TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
    #[inline(always)]
    pub unsafe fn from_tagged_cleared_weak_value(other: TaggedClearedWeakValue) -> Self {
        Self {
            base: TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::with_ptr(other.base.ptr()),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_weak<U: Copy>(other: TaggedWeak<Weak<U>>) -> Self {
        Self {
            base: TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::with_ptr(other.base.base.ptr()),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_union_3<U: Copy>(
        other: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> Self {
        Self {
            base: TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::with_ptr(other.base.ptr()),
            _of: std::marker::PhantomData,
        }
    }
}

impl TaggedMaybeObject {
    #[inline(always)]
    pub unsafe fn from_tagged_field_type(other: Tagged<FieldType, TaggedObject>) -> Self {
        Self {
            base: TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::with_ptr(other.base.base.ptr()),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_heap_object(other: TaggedHeapObject) -> Self {
        Self {
            base: TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::with_ptr(other.base.ptr()),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_heap_object_weak(other: TaggedHeapObjectWeak) -> Self {
        Self {
            base: TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::with_ptr(other.base.ptr()),
            _of: std::marker::PhantomData,
        }
    }

    /// For the very specific MaybeObject case, allow the public constructor.
    #[inline(always)]
    pub unsafe fn with_ptr(ptr: usize) -> Self {
        Self {
            base: TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::with_ptr(ptr),
            _of: std::marker::PhantomData,
        }
    }
}

impl TaggedHeapObjectReference {
    #[inline(always)]
    pub unsafe fn with_other(other: TaggedHeapObject, type_: HeapObjectReferenceType) -> Self {
        Self {
            base: TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::with_ptr(
                if matches!(type_, HeapObjectReferenceType::WEAK) {
                    make_weak_heap_object(other).base.ptr()
                } else {
                    make_strong_heap_object(other).base.ptr()
                },
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl<U_2: Copy, T: Copy, U: Copy> v8_local_handle::New<Tagged<U_2>, U_2> for TaggedUnion<T, U>
where
    U: tagged_impl::New<usize>,
{
    #[inline(always)]
    unsafe fn new(other: Tagged<U_2>) -> Self { TaggedUnion::<T, U>::from_tagged::<U_2>(other) }
}

impl<V: Copy, T: Copy, U: Copy> v8_local_handle::New<TaggedReadOnly<ReadOnly<V>, Tagged<V>>, ReadOnly<V>>
    for TaggedUnion<T, U>
where
    U: tagged_impl::New<usize>,
{
    #[inline(always)]
    unsafe fn new(other: TaggedReadOnly<ReadOnly<V>, Tagged<V>>) -> Self {
        TaggedUnion::<T, U>::from_tagged_read_only::<V>(other)
    }
}

impl<U_2: Copy, T: Copy, U: Copy> v8_local_handle::New<TaggedUnion<U_2>, U_2> for TaggedUnion<T, U>
where
    U: tagged_impl::New<usize>,
{
    #[inline(always)]
    unsafe fn new(other: TaggedUnion<U_2>) -> Self { TaggedUnion::<T, U>::from_tagged_union::<U_2>(other) }
}

impl<T: Copy> v8_local_handle::New<TaggedClearedWeakValue, ClearedWeakValue>
    for TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn new(other: TaggedClearedWeakValue) -> Self {
        TaggedUnion::<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_cleared_weak_value(
            other,
        )
    }
}

impl<U: Copy, T: Copy> v8_local_handle::New<TaggedWeak<Weak<U>>, Weak<U>>
    for TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn new(other: TaggedWeak<Weak<U>>) -> Self {
        TaggedUnion::<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<U>(other)
    }
}

impl<T: Copy, U: Copy> v8_local_handle::New<TaggedObject, Object> for TaggedUnion<T, U>
where
    U: tagged_impl::New<usize>,
{
    #[inline(always)]
    unsafe fn new(other: TaggedObject) -> Self { TaggedUnion::<T, U>::from_tagged_object(other) }
}

impl<T: Copy, U: Copy> v8_local_handle::New<TaggedSmi, Smi> for TaggedUnion<T, U>
where
    U: tagged_impl::New<usize>,
{
    #[inline(always)]
    unsafe fn new(other: TaggedSmi) -> Self { TaggedUnion::<T, U>::from_tagged_smi(other) }
}

impl v8_local_handle::New<TaggedHeapObjectWeak, Weak<HeapObject>> for TaggedMaybeObject {
    #[inline(always)]
    unsafe fn new(other: TaggedHeapObjectWeak) -> Self { TaggedMaybeObject::from_tagged_heap_object_weak(other) }
}

impl tagged_impl::New<usize> for TaggedMaybeObject {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { TaggedMaybeObject::with_ptr(ptr) }
}

impl<T: Copy> tagged_impl::New<usize> for TaggedUnion<T> {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { <TaggedUnion<T>>::with_ptr_2(ptr) }
}

impl<T: Copy, U: Copy> tagged_impl::New<usize>
    for TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self {
        TaggedUnion::<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr_2(ptr)
    }
}

impl<T: Copy> tagged_impl::New<usize> for TaggedUnion<T, TaggedObject> {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { TaggedUnion::<T, TaggedObject>::with_ptr_2(ptr) }
}

impl tagged_impl::New<usize> for TaggedSmiUnionCellJSArrayBufferView {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { TaggedSmiUnionCellJSArrayBufferView::with_ptr_2(ptr) }
}

impl tagged_impl::New<usize> for TaggedSmiUnionHeapNumber {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { TaggedSmiUnionHeapNumber::with_ptr_2(ptr) }
}

impl tagged_impl::New<usize> for TaggedSmiUnionMapTransitionArray {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { TaggedSmiUnionMapTransitionArray::with_ptr_2(ptr) }
}

impl tagged_impl::New<usize> for TaggedSmiUnionMapMap {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { TaggedSmiUnionMapMap::with_ptr_2(ptr) }
}

impl tagged_impl::New<usize> for TaggedSmiUnionTrustedObjectTrustedObject {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { TaggedSmiUnionTrustedObjectTrustedObject::with_ptr_2(ptr) }
}

/// Generic Tagged<T> for any T that is a subclass of HeapObject. There are
/// separate Tagged<T> specialaizations for T==Smi and T==Object, so we know that
/// all other Tagged<T> are definitely pointers and not Smis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged<T, U = TaggedHeapObject> {
    pub base: U,
    pub _of: std::marker::PhantomData<T>,
}

pub type TaggedGlobalDictionary = Tagged<Dictionary<GlobalDictionary, GlobalDictionaryShape>>;

pub type TaggedNameDictionaryDictionary = Tagged<Dictionary<NameDictionary, NameDictionaryShape>>;

pub type TaggedNumberDictionaryDictionary = Tagged<Dictionary<NumberDictionary, NumberDictionaryShape>>;

pub type TaggedSimpleNameDictionary = Tagged<Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape>>;

pub type TaggedSimpleNumberDictionary = Tagged<Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>>;

pub type TaggedFixedInt32Array = Tagged<FixedIntegerArrayBase<i32, ByteArray>>;

pub type TaggedFixedUInt32Array = Tagged<FixedIntegerArrayBase<u32, ByteArray>>;

pub type TaggedFixedUInt16Array = Tagged<FixedIntegerArrayBase<u16, ByteArray>>;

pub type TaggedModuleEvaluated = Tagged<ModuleInState<Module, { ModuleStatus::Evaluated as i32 }>>;

pub type TaggedModuleEvaluatedError = Tagged<ModuleInState<Module, { ModuleStatus::EvaluatedError as i32 }>>;

pub type TaggedModuleEvaluatingAsync = Tagged<ModuleInState<Module, { ModuleStatus::EvaluatingAsync as i32 }>>;

pub type TaggedModuleFirst = Tagged<ModuleInState<Module, { ModuleStatus::Unlinked as i32 }>>;

pub type TaggedModuleLinked = Tagged<ModuleInState<Module, { ModuleStatus::Linked as i32 }>>;

pub type TaggedModulePreLinking = Tagged<ModuleInState<Module, { ModuleStatus::PreLinking as i32 }>>;

pub type TaggedSourceTextModuleInStateEvaluated =
    Tagged<ModuleInState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>>;

pub type TaggedSourceTextModuleInStateEvaluatedError =
    Tagged<ModuleInState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>>;

pub type TaggedSourceTextModuleInStateEvaluating =
    Tagged<ModuleInState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>;

pub type TaggedSourceTextModuleInStateEvaluatingAsync =
    Tagged<ModuleInState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>;

pub type TaggedSourceTextModuleInStateLinked = Tagged<ModuleInState<SourceTextModule, { ModuleStatus::Linked as i32 }>>;

pub type TaggedSourceTextModuleInStateLinking =
    Tagged<ModuleInState<SourceTextModule, { ModuleStatus::Linking as i32 }>>;

pub type TaggedSourceTextModuleInStatePreLinking =
    Tagged<ModuleInState<SourceTextModule, { ModuleStatus::PreLinking as i32 }>>;

pub type TaggedSyntheticModuleEvaluated = Tagged<ModuleInState<SyntheticModule, { ModuleStatus::Evaluated as i32 }>>;

pub type TaggedSyntheticModuleEvaluating = Tagged<ModuleInState<SyntheticModule, { ModuleStatus::Evaluating as i32 }>>;

pub type TaggedSyntheticModuleLinked = Tagged<ModuleInState<SyntheticModule, { ModuleStatus::Linked as i32 }>>;

pub type TaggedSyntheticModulePreLinking = Tagged<ModuleInState<SyntheticModule, { ModuleStatus::PreLinking as i32 }>>;

pub type TaggedFixedArrayTaggedArrayBase = Tagged<TaggedArrayBase<FixedArray, Object>>;

impl<T: Copy> Tagged<T> {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: TaggedHeapObject::new(), _of: std::marker::PhantomData } }

    /// Allow implicit conversion from const T* to Tagged<T>.
    /// TODO(leszeks): Make this more const-correct.
    /// TODO(leszeks): Consider making this an explicit conversion.
    /// NOLINTNEXTLINE
    #[inline(always)]
    pub unsafe fn from_ptr(ptr: *const T) -> Self {
        Self {
            base: TaggedHeapObject::with_ptr((ptr as usize).wrapping_add(HEAP_OBJECT_TAG as usize)),
            _of: std::marker::PhantomData,
        }
    }

    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn assign<U: Copy, U_2: Copy>(this: *mut Self, other: U) -> *mut Self
    where
        Self: v8_local_handle::New<U, U_2>,
    {
        *this = <Self as v8_local_handle::New<U, U_2>>::new(other);
        this
    }

    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn from_tagged_read_only(other: TaggedReadOnly<ReadOnly<T>, Self>) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged<U: Copy>(other: Tagged<U>) -> Self {
        Self { base: other.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_union<U: Copy>(other: TaggedUnion<U>) -> Self {
        Self { base: other.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_internalized_string(other: TaggedInternalizedString) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_undefined(other: TaggedUndefinedReadOnly) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn deref(self) -> *mut T { self.to_raw_ptr() }

    #[inline(always)]
    pub unsafe fn arrow(self) -> *mut T { self.to_raw_ptr() }

    #[inline(always)]
    pub unsafe fn to_raw_ptr(self) -> *mut T {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(HEAP_OBJECT_TAG as usize) as *mut T
    }
}

impl Tagged<FixedArrayBase> {
    #[inline(always)]
    pub unsafe fn assign_byte_array(this: *mut Self, other: TaggedByteArrayReadOnly) -> *mut Self {
        *this = Self::from_tagged_byte_array(other);
        this
    }

    #[inline(always)]
    pub unsafe fn assign_fixed_array(this: *mut Self, other: TaggedFixedArrayReadOnly) -> *mut Self {
        *this = Self::from_tagged_fixed_array(other);
        this
    }

    #[inline(always)]
    pub unsafe fn assign_number_dictionary(this: *mut Self, other: TaggedNumberDictionaryReadOnly) -> *mut Self {
        *this = Self::from_tagged_number_dictionary(other);
        this
    }

    #[inline(always)]
    pub unsafe fn from_tagged_byte_array(other: TaggedByteArrayReadOnly) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_fixed_array(other: TaggedFixedArrayReadOnly) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_number_dictionary(other: TaggedNumberDictionaryReadOnly) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }
}

impl Tagged<Boolean> {
    #[inline(always)]
    pub unsafe fn from_tagged_false(other: TaggedFalse) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_true(other: TaggedTrue) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }
}

impl Tagged<Hole> {
    #[inline(always)]
    pub unsafe fn from_tagged_hash_table_hole(other: TaggedHashTableHole) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }
}

impl Tagged<PrimitiveHeapObject> {
    #[inline(always)]
    pub unsafe fn from_tagged_null(other: TaggedNullReadOnly) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }
}

impl<T: Copy, U: Copy> Tagged<T, U> {
    #[inline(always)]
    pub unsafe fn with_ptr(ptr: usize) -> Self
    where
        U: tagged_impl::New<usize>,
    {
        Self { base: <U as tagged_impl::New<usize>>::new(ptr), _of: std::marker::PhantomData }
    }
}

impl<T: Copy> scope::New for Tagged<T> {
    #[inline(always)]
    unsafe fn new() -> Self { <Tagged<T>>::new() }
}

impl<T: Copy> New<T> for Tagged<T> {
    #[inline(always)]
    unsafe fn new(ptr: *const T) -> Self { <Tagged<T>>::from_ptr(ptr) }
}

pub trait New_2<T, U>: Sized {
    unsafe fn new(other: TaggedReadOnly<U, Tagged<T>>) -> Tagged<Boolean>;
}

impl<T: Copy> v8_local_handle::New<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>> for Tagged<T> {
    #[inline(always)]
    unsafe fn new(other: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> Self { <Tagged<T>>::from_tagged_read_only(other) }
}

impl New_2<False, ReadOnly<False>> for Tagged<Boolean> {
    #[inline(always)]
    unsafe fn new(other: TaggedFalse) -> Self { <Tagged<Boolean>>::from_tagged_false(other) }
}

impl New_2<True, ReadOnly<True>> for Tagged<Boolean> {
    #[inline(always)]
    unsafe fn new(other: TaggedTrue) -> Self { <Tagged<Boolean>>::from_tagged_true(other) }
}

impl<U: Copy, T: Copy> v8_local_handle::New<Tagged<U>, U> for Tagged<T> {
    #[inline(always)]
    unsafe fn new(other: Tagged<U>) -> Self { <Tagged<T>>::from_tagged::<U>(other) }
}

impl<U: Copy, T: Copy> v8_local_handle::New<TaggedUnion<U>, U> for Tagged<T> {
    #[inline(always)]
    unsafe fn new(other: TaggedUnion<U>) -> Self { <Tagged<T>>::from_tagged_union::<U>(other) }
}

impl<T: Copy, U: Copy> tagged_impl::New<usize> for Tagged<T, U>
where
    U: tagged_impl::New<usize>,
{
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { Tagged::<T, U>::with_ptr(ptr) }
}

/// Specialized Tagged<T> for read-only references to T, which are known to be
/// subclasses of HeapObject in ReadOnlySpace.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedReadOnly<T, U> {
    pub base: U,
    pub _of: std::marker::PhantomData<T>,
}

pub type TaggedArgumentsMarker = TaggedReadOnly<ReadOnly<ArgumentsMarker>, Tagged<ArgumentsMarker>>;

pub type TaggedArrayBoilerplateDescription =
    TaggedReadOnly<ReadOnly<ArrayBoilerplateDescription>, Tagged<ArrayBoilerplateDescription>>;

pub type TaggedArrayListReadOnly = TaggedReadOnly<ReadOnly<ArrayList>, Tagged<ArrayList>>;

pub type TaggedBasicBlockCountersMarker =
    TaggedReadOnly<ReadOnly<BasicBlockCountersMarker>, Tagged<BasicBlockCountersMarker>>;

pub type TaggedBoolean = TaggedReadOnly<ReadOnly<Boolean>, Tagged<Boolean>>;

pub type TaggedByteArrayReadOnly = TaggedReadOnly<ReadOnly<ByteArray>, Tagged<ByteArray>>;

pub type TaggedCellReadOnly = TaggedReadOnly<ReadOnly<Cell>, Tagged<Cell>>;

pub type TaggedClosureFeedbackCellArray =
    TaggedReadOnly<ReadOnly<ClosureFeedbackCellArray>, Tagged<ClosureFeedbackCellArray>>;

pub type TaggedContextCell = TaggedReadOnly<ReadOnly<ContextCell>, Tagged<ContextCell>>;

pub type TaggedDescriptorArrayReadOnly = TaggedReadOnly<ReadOnly<DescriptorArray>, Tagged<DescriptorArray>>;

pub type TaggedEnumCache = TaggedReadOnly<ReadOnly<EnumCache>, Tagged<EnumCache>>;

pub type TaggedExceptionHoleReadOnly = TaggedReadOnly<ReadOnly<ExceptionHole>, Tagged<ExceptionHole>>;

pub type TaggedFalse = TaggedReadOnly<ReadOnly<False>, Tagged<False>>;

pub type TaggedFeedbackCell = TaggedReadOnly<ReadOnly<FeedbackCell>, Tagged<FeedbackCell>>;

pub type TaggedFeedbackMetadata = TaggedReadOnly<ReadOnly<FeedbackMetadata>, Tagged<FeedbackMetadata>>;

pub type TaggedFixedArrayReadOnly = TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>>;

pub type TaggedHashSeedWrapper = TaggedReadOnly<ReadOnly<HashSeedWrapper>, Tagged<HashSeedWrapper>>;

pub type TaggedHashTableHole = TaggedReadOnly<ReadOnly<HashTableHole>, Tagged<HashTableHole>>;

pub type TaggedHeapNumberReadOnly = TaggedReadOnly<ReadOnly<HeapNumber>, Tagged<HeapNumber>>;

pub type TaggedHeapObjectReadOnly = TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>;

pub type TaggedInterceptorInfo = TaggedReadOnly<ReadOnly<InterceptorInfo>, Tagged<InterceptorInfo>>;

pub type TaggedInternalizedString = TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>;

pub type TaggedMapReadOnly = TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>;

pub type TaggedNameDictionaryReadOnly = TaggedReadOnly<ReadOnly<NameDictionary>, Tagged<NameDictionary>>;

pub type TaggedNullReadOnly = TaggedReadOnly<ReadOnly<Null>, Tagged<Null>>;

pub type TaggedNumberDictionaryReadOnly = TaggedReadOnly<ReadOnly<NumberDictionary>, Tagged<NumberDictionary>>;

pub type TaggedObjectBoilerplateDescription =
    TaggedReadOnly<ReadOnly<ObjectBoilerplateDescription>, Tagged<ObjectBoilerplateDescription>>;

pub type TaggedOptimizedOut = TaggedReadOnly<ReadOnly<OptimizedOut>, Tagged<OptimizedOut>>;

pub type TaggedOrderedHashMap = TaggedReadOnly<ReadOnly<OrderedHashMap>, Tagged<OrderedHashMap>>;

pub type TaggedOrderedHashSet = TaggedReadOnly<ReadOnly<OrderedHashSet>, Tagged<OrderedHashSet>>;

pub type TaggedOrderedNameDictionary = TaggedReadOnly<ReadOnly<OrderedNameDictionary>, Tagged<OrderedNameDictionary>>;

pub type TaggedPromiseHole = TaggedReadOnly<ReadOnly<PromiseHole>, Tagged<PromiseHole>>;

pub type TaggedPropertyArray = TaggedReadOnly<ReadOnly<PropertyArray>, Tagged<PropertyArray>>;

pub type TaggedPropertyCellHole = TaggedReadOnly<ReadOnly<PropertyCellHole>, Tagged<PropertyCellHole>>;

pub type TaggedRegisteredSymbolTable = TaggedReadOnly<ReadOnly<RegisteredSymbolTable>, Tagged<RegisteredSymbolTable>>;

pub type TaggedScopeInfoReadOnly = TaggedReadOnly<ReadOnly<ScopeInfo>, Tagged<ScopeInfo>>;

pub type TaggedSelfReferenceMarker = TaggedReadOnly<ReadOnly<SelfReferenceMarker>, Tagged<SelfReferenceMarker>>;

pub type TaggedStaleRegister = TaggedReadOnly<ReadOnly<StaleRegister>, Tagged<StaleRegister>>;

pub type TaggedStringReadOnly = TaggedReadOnly<ReadOnly<String>, Tagged<String>>;

pub type TaggedSwissNameDictionary = TaggedReadOnly<ReadOnly<SwissNameDictionary>, Tagged<SwissNameDictionary>>;

pub type TaggedSymbol = TaggedReadOnly<ReadOnly<Symbol>, Tagged<Symbol>>;

pub type TaggedTdzHole = TaggedReadOnly<ReadOnly<TdzHole>, Tagged<TdzHole>>;

pub type TaggedTerminationException = TaggedReadOnly<ReadOnly<TerminationException>, Tagged<TerminationException>>;

pub type TaggedTheHoleReadOnly = TaggedReadOnly<ReadOnly<TheHole>, Tagged<TheHole>>;

pub type TaggedTrue = TaggedReadOnly<ReadOnly<True>, Tagged<True>>;

pub type TaggedUndefinedReadOnly = TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>;

pub type TaggedUninitializedHole = TaggedReadOnly<ReadOnly<UninitializedHole>, Tagged<UninitializedHole>>;

pub type TaggedWasmNull = TaggedReadOnly<ReadOnly<WasmNull>, Tagged<WasmNull>>;

pub type TaggedWeakArrayListReadOnly = TaggedReadOnly<ReadOnly<WeakArrayList>, Tagged<WeakArrayList>>;

pub type TaggedWeakFixedArrayReadOnly = TaggedReadOnly<ReadOnly<WeakFixedArray>, Tagged<WeakFixedArray>>;

impl TaggedBoolean {
    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn new<T: Copy>(other: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> Self
    where
        Tagged<Boolean>: New_2<T, ReadOnly<T>>,
    {
        Self { base: <Tagged<Boolean> as New_2<T, ReadOnly<T>>>::new(other), _of: std::marker::PhantomData }
    }
}

impl TaggedHeapObjectReadOnly {
    #[inline(always)]
    pub unsafe fn new<T: Copy>(other: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }
}

impl<T: Copy, U: Copy> TaggedReadOnly<ReadOnly<T>, U> {
    #[inline(always)]
    pub unsafe fn from_usize(ptr: usize) -> Self
    where
        U: tagged_impl::New<usize>,
    {
        Self { base: <U as tagged_impl::New<usize>>::new(ptr), _of: std::marker::PhantomData }
    }
}

impl<T: Copy> v8_local_handle::New<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>> for TaggedHeapObjectReadOnly {
    #[inline(always)]
    unsafe fn new(other: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> Self { TaggedHeapObjectReadOnly::new::<T>(other) }
}

impl<T: Copy, U: Copy> tagged_impl::New<usize> for TaggedReadOnly<ReadOnly<T>, U>
where
    U: tagged_impl::New<usize>,
{
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { TaggedReadOnly::<ReadOnly<T>, U>::from_usize(ptr) }
}

/// Specialized Tagged<T> for cleared weak values. This is only used, in
/// practice, for conversions from Tagged<ClearedWeakValue> to a
/// Tagged<MaybeWeak<T>>, where subtyping rules mean that this works for
/// aribitrary T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedClearedWeakValue {
    pub base: TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
}

impl TaggedClearedWeakValue {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self {
        Self { base: TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::with_ptr(ptr) }
    }
}

impl tagged_impl::New<usize> for TaggedClearedWeakValue {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { TaggedClearedWeakValue::new(ptr) }
}

/// Specialized Tagged<T> for weak references to T, which are known to be
/// subclasses of HeapObject (Smis can't be weak).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedWeak<T> {
    pub base: TaggedHeapObjectWeak,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> TaggedWeak<Weak<T>> {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self {
        Self { base: TaggedHeapObjectWeak::from_usize(ptr), _of: std::marker::PhantomData }
    }
}

impl<T: Copy> tagged_impl::New<usize> for TaggedWeak<Weak<T>> {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { TaggedWeak::<Weak<T>>::new(ptr) }
}

/// Convert a reference to T into a definitely weak reference to T.
#[inline]
pub unsafe fn make_weak<T: Copy>(value: Tagged<T>) -> TaggedWeak<Weak<T>> {
    TaggedWeak::<Weak<T>>::new(value.base.base.ptr() | WEAK_HEAP_OBJECT_TAG as usize)
}

#[inline]
pub unsafe fn make_weak_heap_object(value: TaggedHeapObject) -> TaggedHeapObjectWeak {
    TaggedHeapObjectWeak::from_usize(value.base.ptr() | WEAK_HEAP_OBJECT_TAG as usize)
}

#[inline]
pub unsafe fn make_weak_null(value: TaggedNullReadOnly) -> TaggedWeak<Weak<Null>> {
    TaggedWeak::<Weak<Null>>::new(value.base.base.base.ptr() | WEAK_HEAP_OBJECT_TAG as usize)
}

#[inline]
pub unsafe fn make_weak_heap_object_reference(value: TaggedHeapObjectReference) -> TaggedHeapObjectWeak {
    TaggedHeapObjectWeak::from_usize(value.base.ptr() | WEAK_HEAP_OBJECT_TAG as usize)
}

/// Convert a Smi or reference to T into a Smi or weak reference to T.
#[inline]
pub unsafe fn make_weak_or_smi(value: TaggedObject) -> TaggedMaybeObject {
    if value.base.is_smi() {
        return TaggedMaybeObject::with_ptr(value.base.ptr());
    }
    TaggedMaybeObject::with_ptr(value.base.ptr() | WEAK_HEAP_OBJECT_TAG as usize)
}

/// Convert a (maybe) weak reference to T into a strong reference to T.
#[inline]
pub unsafe fn make_strong_heap_object(value: TaggedHeapObject) -> TaggedHeapObject {
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    TaggedHeapObject::with_ptr(value.base.ptr() & (!WEAK_HEAP_OBJECT_TAG | HEAP_OBJECT_TAG) as usize)
}

#[inline]
pub unsafe fn make_strong_union<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnion<Union<T, Weak<U>>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> V
where
    V: tagged_impl::New<usize>,
{
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    <V as tagged_impl::New<usize>>::new(value.base.ptr() & (!WEAK_HEAP_OBJECT_TAG | HEAP_OBJECT_TAG) as usize)
}

#[inline]
pub unsafe fn make_strong<T: Copy>(value: TaggedWeak<Weak<T>>) -> Tagged<T> {
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    <Tagged<T>>::with_ptr(value.base.base.ptr() & (!WEAK_HEAP_OBJECT_TAG | HEAP_OBJECT_TAG) as usize)
}
