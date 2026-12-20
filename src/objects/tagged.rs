// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged.h

use crate::include::v8_internal::{Internals, kHeapObjectTag, kNullAddress, kSmiTagSize, kWeakHeapObjectTag};
use crate::src::common::globals::{HeapObjectReferenceType, heap_object_reference_type};
use crate::src::ic::handler_configuration::LoadHandler;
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
use crate::src::objects::module::{JSModuleNamespace, Module, internal_Module_InState_25c13};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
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
pub struct internal_Tagged_351e1<T, U = Tagged_HeapObject> {
    pub base: U,
    pub _of: std::marker::PhantomData<T>,
}

pub type Tagged_Union_ArrayList_Undefined = internal_Tagged_351e1<internal_Union_e13b5<ArrayList, Undefined>>;

pub type Tagged_531d = internal_Tagged_351e1<internal_Union_e13b5<AsyncGeneratorRequest, Undefined>>;

pub type Tagged_Union_ByteArray_FixedArray = internal_Tagged_351e1<internal_Union_e13b5<ByteArray, FixedArray>>;

pub type Tagged_5761 = internal_Tagged_351e1<internal_Union_e13b5<BytecodeArray, InterpreterData>>;

pub type Tagged_Union_Cell_Undefined = internal_Tagged_351e1<internal_Union_e13b5<Cell, Undefined>>;

pub type Tagged_Union_Code_BytecodeArray = internal_Tagged_351e1<internal_Union_e13b5<Code, BytecodeArray>>;

pub type Tagged_Union_CoverageInfo_Undefined = internal_Tagged_351e1<internal_Union_e13b5<CoverageInfo, Undefined>>;

pub type Tagged_Union_DependentCode_Map = internal_Tagged_351e1<internal_Union_e13b5<DependentCode, Map>>;

pub type Tagged_Union_DescriptorArray_WasmStruct =
    internal_Tagged_351e1<internal_Union_e13b5<DescriptorArray, WasmStruct>>;

pub type Tagged_Union_ExceptionHole_String_ = internal_Tagged_351e1<internal_Union_e13b5<ExceptionHole, String_>>;

pub type Tagged_Union_FixedArray_ByteArray = internal_Tagged_351e1<internal_Union_e13b5<FixedArray, ByteArray>>;

pub type Tagged_803d = internal_Tagged_351e1<internal_Union_e13b5<FixedArray, NumberDictionary>>;

pub type Tagged_Union_FixedArray_Weak_ByteArray =
    internal_Tagged_351e1<Union_FixedArray_Weak_ByteArray, TaggedImpl<0, usize>>;

pub type Tagged_Union_FixedArray_Weak_FixedArray =
    internal_Tagged_351e1<Union_FixedArray_Weak_FixedArray, TaggedImpl<0, usize>>;

pub type Tagged_Union_FunctionTemplateInfo_Null =
    internal_Tagged_351e1<internal_Union_e13b5<FunctionTemplateInfo, Null>>;

pub type Tagged_24bc = internal_Tagged_351e1<internal_Union_e13b5<FunctionTemplateInfo, Undefined>>;

pub type Tagged_17a2 = internal_Tagged_351e1<internal_Union_e13b5<FunctionTemplateRareData, Undefined>>;

pub type Tagged_e6f4 = internal_Tagged_351e1<internal_Union_e13b5<HeapNumber, UninitializedHeapNumber>>;

pub type Tagged_HeapObjectReference = internal_Tagged_351e1<HeapObjectReference, TaggedImpl<0, usize>>;

pub type Tagged_Union_JSArrayBuffer_Undefined = internal_Tagged_351e1<internal_Union_e13b5<JSArrayBuffer, Undefined>>;

pub type Tagged_142c = internal_Tagged_351e1<internal_Union_e13b5<JSFinalizationRegistry, Undefined>>;

pub type Tagged_Union_JSFunction_Smi = internal_Tagged_351e1<internal_Union_e13b5<JSFunction, Smi>, Tagged_Object>;

pub type Tagged_Union_JSFunction_Undefined = internal_Tagged_351e1<internal_Union_e13b5<JSFunction, Undefined>>;

pub type Tagged_0862 = internal_Tagged_351e1<internal_Union_e13b5<JSModuleNamespace, Undefined>>;

pub type Tagged_Union_JSObject_JSProxy = internal_Tagged_351e1<internal_Union_e13b5<JSObject, JSProxy>>;

pub type Tagged_Union_JSObject_TheHole = internal_Tagged_351e1<internal_Union_e13b5<JSObject, TheHole>>;

pub type Tagged_JSObjectOrUndefined = internal_Tagged_351e1<internal_Union_e13b5<JSObject, Undefined>>;

pub type Tagged_Union_JSPromise_Undefined = internal_Tagged_351e1<internal_Union_e13b5<JSPromise, Undefined>>;

pub type Tagged_JSPrototype = internal_Tagged_351e1<internal_Union_e13b5<JSReceiver, Null>>;

pub type Tagged_Union_JSReceiver_Undefined = internal_Tagged_351e1<internal_Union_e13b5<JSReceiver, Undefined>>;

pub type Tagged_6463 = internal_Tagged_351e1<internal_Union_e13b5<JSTemporalZonedDateTime, Null>>;

pub type Tagged_Union_Map_PropertyCell = internal_Tagged_351e1<internal_Union_e13b5<Map, PropertyCell>>;

pub type Tagged_Union_Name_Smi = internal_Tagged_351e1<internal_Union_e13b5<Name, Smi>, Tagged_Object>;

pub type Tagged_Union_Name_Undefined = internal_Tagged_351e1<internal_Union_e13b5<Name, Undefined>>;

pub type Tagged_Union_Null_Weak_Map = internal_Tagged_351e1<Union_Null_Weak_Map, TaggedImpl<0, usize>>;

pub type Tagged_Union_Object_Hole = internal_Tagged_351e1<internal_Union_e13b5<Object, Hole>, Tagged_Object>;

pub type Tagged_faf3 = internal_Tagged_351e1<internal_Union_e13b5<PrototypeSharedClosureInfo, Undefined>>;

pub type Tagged_5b2e = internal_Tagged_351e1<Union_2cbb, TaggedImpl<0, usize>>;

pub type Tagged_Union_ScopeInfo_TheHole = internal_Tagged_351e1<internal_Union_e13b5<ScopeInfo, TheHole>>;

pub type Tagged_Union_ScopeInfo_Undefined = internal_Tagged_351e1<internal_Union_e13b5<ScopeInfo, Undefined>>;

pub type Tagged_Union_SharedFunctionInfo_Script =
    internal_Tagged_351e1<internal_Union_e13b5<SharedFunctionInfo, Script>>;

pub type Tagged_99d4 = internal_Tagged_351e1<internal_Union_e13b5<SharedFunctionInfo, Undefined>>;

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

pub type Tagged_Union_SourceTextModule_TheHole = internal_Tagged_351e1<internal_Union_e13b5<SourceTextModule, TheHole>>;

pub type Tagged_Union_StackTraceInfo_TheHole = internal_Tagged_351e1<internal_Union_e13b5<StackTraceInfo, TheHole>>;

pub type Tagged_Union_String__Undefined = internal_Tagged_351e1<internal_Union_e13b5<String_, Undefined>>;

pub type Tagged_Union_TheHole_JSObject = internal_Tagged_351e1<internal_Union_e13b5<TheHole, JSObject>>;

pub type Tagged_Union_TheHole_StringSet = internal_Tagged_351e1<internal_Union_e13b5<TheHole, StringSet>>;

pub type Tagged_Union_TheHole_WeakFixedArray = internal_Tagged_351e1<internal_Union_e13b5<TheHole, WeakFixedArray>>;

pub type Tagged_a6bc = internal_Tagged_351e1<Union_TransitionArray_Map_Weak_Map, TaggedImpl<0, usize>>;

pub type Tagged_e5ba = internal_Tagged_351e1<
    internal_Union_e13b5<UncompiledDataWithoutPreparseDataWithJob, UncompiledDataWithPreparseData>,
>;

pub type Tagged_Union_Undefined_AccessCheckInfo =
    internal_Tagged_351e1<internal_Union_e13b5<Undefined, AccessCheckInfo>>;

pub type Tagged_Union_Undefined_FixedArray = internal_Tagged_351e1<internal_Union_e13b5<Undefined, FixedArray>>;

pub type Tagged_Union_Undefined_FixedDoubleArray =
    internal_Tagged_351e1<internal_Union_e13b5<Undefined, FixedDoubleArray>>;

pub type Tagged_cc7d = internal_Tagged_351e1<internal_Union_e13b5<Undefined, FunctionTemplateInfo>>;

pub type Tagged_Union_Undefined_InterceptorInfo =
    internal_Tagged_351e1<internal_Union_e13b5<Undefined, InterceptorInfo>>;

pub type Tagged_Union_Undefined_JSFunction = internal_Tagged_351e1<internal_Union_e13b5<Undefined, JSFunction>>;

pub type Tagged_Union_Undefined_JSReceiver = internal_Tagged_351e1<internal_Union_e13b5<Undefined, JSReceiver>>;

pub type Tagged_afe1 = internal_Tagged_351e1<internal_Union_e13b5<Undefined, ObjectTemplateInfo>>;

pub type Tagged_Union_Undefined_WeakCell = internal_Tagged_351e1<internal_Union_e13b5<Undefined, WeakCell>>;

pub type Tagged_Union_WasmCustomMapWrapper_Null =
    internal_Tagged_351e1<internal_Union_e13b5<WasmCustomMapWrapper, Null>>;

pub type Tagged_8a87 = internal_Tagged_351e1<internal_Union_e13b5<WasmTrustedInstanceData, WasmImportData>>;

pub type Tagged_Union_Weak_FixedArray_ByteArray =
    internal_Tagged_351e1<Union_Weak_FixedArray_ByteArray, TaggedImpl<0, usize>>;

pub type Tagged_6c12 = internal_Tagged_351e1<Union_Weak_FixedArray_Weak_ByteArray, TaggedImpl<0, usize>>;

pub type Tagged_Union_WeakArrayList_Undefined = internal_Tagged_351e1<internal_Union_e13b5<WeakArrayList, Undefined>>;

pub type Tagged_Union_WeakCell_Undefined = internal_Tagged_351e1<internal_Union_e13b5<WeakCell, Undefined>>;

pub type Tagged_efc8 = internal_Tagged_351e1<internal_Union_e13b5<WeakFixedArray, WeakArrayList>>;

impl<T: Copy> internal_Tagged_351e1<T> {
    #[inline(always)]
    pub unsafe fn internal_new_2bde7() -> Self {
        Self { base: Tagged_HeapObject::new(), _of: std::marker::PhantomData }
    }

    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn internal_new_T_674_418ab<U: Copy>(other: internal_Tagged_c3d49<U>) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_674_75701<U: Copy>(
        other: internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U>>,
    ) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_674_03053<U: Copy>(other: internal_Tagged_351e1<U>) -> Self {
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

impl<T: Copy, U: Copy> internal_Tagged_351e1<internal_Union_e13b5<T, U>> {
    #[inline(always)]
    pub unsafe fn internal_op_assign_T_664_43cd3<U_2: Copy>(
        this: *mut Self,
        other: internal_Tagged_c3d49<U_2>,
    ) -> *mut Self {
        *this = Self::internal_new_T_674_418ab::<U_2>(other);
        this
    }
}

impl internal_Tagged_351e1<Union_BytecodeArray_0e2d> {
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
        other: internal_Tagged_c3d49<U>,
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
    pub unsafe fn internal_new_T_674_e6ea9<U: Copy>(other: internal_Tagged_c3d49<U>) -> Self {
        Self { base: TaggedImpl::<0, usize>::new_T(other.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_674_a92d7<U: Copy>(
        other: internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U>>,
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
    pub unsafe fn internal_new_T_674_97d97<U: Copy>(other: internal_Tagged_c3d49<U>) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_Tagged_Smi_674_36c61(other: Tagged_Smi) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_674_d916f<U: Copy>(
        other: internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U>>,
    ) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_674_b1c67<U: Copy>(other: internal_Tagged_351e1<U>) -> Self {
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
pub struct internal_Tagged_c3d49<T, U = Tagged_HeapObject> {
    pub base: U,
    pub _of: std::marker::PhantomData<T>,
}

pub type Tagged_99a5 = internal_Tagged_c3d49<Dictionary<GlobalDictionary, GlobalDictionaryShape>>;

pub type Tagged_ca7e = internal_Tagged_c3d49<Dictionary<NameDictionary, NameDictionaryShape>>;

pub type Tagged_0ec5 = internal_Tagged_c3d49<Dictionary<NumberDictionary, NumberDictionaryShape>>;

pub type Tagged_19df = internal_Tagged_c3d49<Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape>>;

pub type Tagged_318a = internal_Tagged_c3d49<Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>>;

pub type Tagged_FixedInt32Array = internal_Tagged_c3d49<FixedIntegerArrayBase<i32, ByteArray>>;

pub type Tagged_FixedUInt32Array = internal_Tagged_c3d49<FixedIntegerArrayBase<u32, ByteArray>>;

pub type Tagged_FixedUInt16Array = internal_Tagged_c3d49<FixedIntegerArrayBase<u16, ByteArray>>;

pub type Tagged_InState_Module_6 = internal_Tagged_c3d49<internal_Module_InState_25c13<Module, 6>>;

pub type Tagged_InState_Module_7 = internal_Tagged_c3d49<internal_Module_InState_25c13<Module, 7>>;

pub type Tagged_InState_Module_5 = internal_Tagged_c3d49<internal_Module_InState_25c13<Module, 5>>;

pub type Tagged_InState_Module_0 = internal_Tagged_c3d49<internal_Module_InState_25c13<Module, 0>>;

pub type Tagged_InState_Module_3 = internal_Tagged_c3d49<internal_Module_InState_25c13<Module, 3>>;

pub type Tagged_InState_Module_1 = internal_Tagged_c3d49<internal_Module_InState_25c13<Module, 1>>;

pub type Tagged_InState_SourceTextModule_6 = internal_Tagged_c3d49<internal_Module_InState_25c13<SourceTextModule, 6>>;

pub type Tagged_InState_SourceTextModule_7 = internal_Tagged_c3d49<internal_Module_InState_25c13<SourceTextModule, 7>>;

pub type Tagged_InState_SourceTextModule_4 = internal_Tagged_c3d49<internal_Module_InState_25c13<SourceTextModule, 4>>;

pub type Tagged_InState_SourceTextModule_5 = internal_Tagged_c3d49<internal_Module_InState_25c13<SourceTextModule, 5>>;

pub type Tagged_InState_SourceTextModule_3 = internal_Tagged_c3d49<internal_Module_InState_25c13<SourceTextModule, 3>>;

pub type Tagged_InState_SourceTextModule_2 = internal_Tagged_c3d49<internal_Module_InState_25c13<SourceTextModule, 2>>;

pub type Tagged_InState_SourceTextModule_1 = internal_Tagged_c3d49<internal_Module_InState_25c13<SourceTextModule, 1>>;

pub type Tagged_InState_SyntheticModule_6 = internal_Tagged_c3d49<internal_Module_InState_25c13<SyntheticModule, 6>>;

pub type Tagged_InState_SyntheticModule_4 = internal_Tagged_c3d49<internal_Module_InState_25c13<SyntheticModule, 4>>;

pub type Tagged_InState_SyntheticModule_3 = internal_Tagged_c3d49<internal_Module_InState_25c13<SyntheticModule, 3>>;

pub type Tagged_InState_SyntheticModule_1 = internal_Tagged_c3d49<internal_Module_InState_25c13<SyntheticModule, 1>>;

pub type Tagged_d38a = internal_Tagged_c3d49<TaggedArrayBase<FixedArray, Object>>;

impl<T: Copy> internal_Tagged_c3d49<T> {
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
        other: internal_Tagged_c3d49<U>,
    ) -> *mut Self {
        *this = Self::internal_new_T_768_2b277::<U>(other);
        this
    }

    #[inline(always)]
    pub unsafe fn internal_op_assign_T_758_6858d<U: Copy>(
        this: *mut Self,
        other: internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U>>,
    ) -> *mut Self {
        *this = Self::internal_new_T_768_ad19d::<U>(other);
        this
    }

    #[inline(always)]
    pub unsafe fn internal_op_assign_T_758_32ee9<U: Copy>(
        this: *mut Self,
        other: internal_Tagged_351e1<U>,
    ) -> *mut Self {
        *this = Self::internal_new_T_768_847ed::<U>(other);
        this
    }

    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn internal_new_T_768_ad19d<U: Copy>(
        other: internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U>>,
    ) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_768_2b277<U: Copy>(other: internal_Tagged_c3d49<U>) -> Self {
        Self { base: other.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_new_T_768_847ed<U: Copy>(other: internal_Tagged_351e1<U>) -> Self {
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
    internal_Tagged_c7fbf<ReadOnly<ArgumentsMarker>, internal_Tagged_c3d49<ArgumentsMarker>>;

pub type Tagged_eaed =
    internal_Tagged_c7fbf<ReadOnly<ArrayBoilerplateDescription>, internal_Tagged_c3d49<ArrayBoilerplateDescription>>;

pub type Tagged_ReadOnly_ArrayList = internal_Tagged_c7fbf<ReadOnly<ArrayList>, internal_Tagged_c3d49<ArrayList>>;

pub type Tagged_1340 =
    internal_Tagged_c7fbf<ReadOnly<BasicBlockCountersMarker>, internal_Tagged_c3d49<BasicBlockCountersMarker>>;

pub type Tagged_ReadOnly_Boolean = internal_Tagged_c7fbf<ReadOnly<Boolean>, internal_Tagged_c3d49<Boolean>>;

pub type Tagged_ReadOnly_ByteArray = internal_Tagged_c7fbf<ReadOnly<ByteArray>, internal_Tagged_c3d49<ByteArray>>;

pub type Tagged_ReadOnly_Cell = internal_Tagged_c7fbf<ReadOnly<Cell>, internal_Tagged_c3d49<Cell>>;

pub type Tagged_ad52 =
    internal_Tagged_c7fbf<ReadOnly<ClosureFeedbackCellArray>, internal_Tagged_c3d49<ClosureFeedbackCellArray>>;

pub type Tagged_ReadOnly_ContextCell = internal_Tagged_c7fbf<ReadOnly<ContextCell>, internal_Tagged_c3d49<ContextCell>>;

pub type Tagged_ReadOnly_DescriptorArray =
    internal_Tagged_c7fbf<ReadOnly<DescriptorArray>, internal_Tagged_c3d49<DescriptorArray>>;

pub type Tagged_ReadOnly_EnumCache = internal_Tagged_c7fbf<ReadOnly<EnumCache>, internal_Tagged_c3d49<EnumCache>>;

pub type Tagged_ReadOnly_ExceptionHole =
    internal_Tagged_c7fbf<ReadOnly<ExceptionHole>, internal_Tagged_c3d49<ExceptionHole>>;

pub type Tagged_ReadOnly_False = internal_Tagged_c7fbf<ReadOnly<False>, internal_Tagged_c3d49<False>>;

pub type Tagged_ReadOnly_FeedbackCell =
    internal_Tagged_c7fbf<ReadOnly<FeedbackCell>, internal_Tagged_c3d49<FeedbackCell>>;

pub type Tagged_ReadOnly_FeedbackMetadata =
    internal_Tagged_c7fbf<ReadOnly<FeedbackMetadata>, internal_Tagged_c3d49<FeedbackMetadata>>;

pub type Tagged_ReadOnly_FixedArray = internal_Tagged_c7fbf<ReadOnly<FixedArray>, internal_Tagged_c3d49<FixedArray>>;

pub type Tagged_ReadOnly_HashSeedWrapper =
    internal_Tagged_c7fbf<ReadOnly<HashSeedWrapper>, internal_Tagged_c3d49<HashSeedWrapper>>;

pub type Tagged_ReadOnly_HashTableHole =
    internal_Tagged_c7fbf<ReadOnly<HashTableHole>, internal_Tagged_c3d49<HashTableHole>>;

pub type Tagged_ReadOnly_HeapNumber = internal_Tagged_c7fbf<ReadOnly<HeapNumber>, internal_Tagged_c3d49<HeapNumber>>;

pub type Tagged_ReadOnly_HeapObject = internal_Tagged_c7fbf<ReadOnly<HeapObject>, Tagged_HeapObject>;

pub type Tagged_ReadOnly_InterceptorInfo =
    internal_Tagged_c7fbf<ReadOnly<InterceptorInfo>, internal_Tagged_c3d49<InterceptorInfo>>;

pub type Tagged_ReadOnly_InternalizedString =
    internal_Tagged_c7fbf<ReadOnly<InternalizedString>, internal_Tagged_c3d49<InternalizedString>>;

pub type Tagged_ReadOnly_Map = internal_Tagged_c7fbf<ReadOnly<Map>, internal_Tagged_c3d49<Map>>;

pub type Tagged_ReadOnly_NameDictionary =
    internal_Tagged_c7fbf<ReadOnly<NameDictionary>, internal_Tagged_c3d49<NameDictionary>>;

pub type Tagged_ReadOnly_Null = internal_Tagged_c7fbf<ReadOnly<Null>, internal_Tagged_c3d49<Null>>;

pub type Tagged_ReadOnly_NumberDictionary =
    internal_Tagged_c7fbf<ReadOnly<NumberDictionary>, internal_Tagged_c3d49<NumberDictionary>>;

pub type Tagged_ba1b =
    internal_Tagged_c7fbf<ReadOnly<ObjectBoilerplateDescription>, internal_Tagged_c3d49<ObjectBoilerplateDescription>>;

pub type Tagged_ReadOnly_OptimizedOut =
    internal_Tagged_c7fbf<ReadOnly<OptimizedOut>, internal_Tagged_c3d49<OptimizedOut>>;

pub type Tagged_ReadOnly_OrderedHashMap =
    internal_Tagged_c7fbf<ReadOnly<OrderedHashMap>, internal_Tagged_c3d49<OrderedHashMap>>;

pub type Tagged_ReadOnly_OrderedHashSet =
    internal_Tagged_c7fbf<ReadOnly<OrderedHashSet>, internal_Tagged_c3d49<OrderedHashSet>>;

pub type Tagged_ReadOnly_OrderedNameDictionary =
    internal_Tagged_c7fbf<ReadOnly<OrderedNameDictionary>, internal_Tagged_c3d49<OrderedNameDictionary>>;

pub type Tagged_ReadOnly_PromiseHole = internal_Tagged_c7fbf<ReadOnly<PromiseHole>, internal_Tagged_c3d49<PromiseHole>>;

pub type Tagged_ReadOnly_PropertyArray =
    internal_Tagged_c7fbf<ReadOnly<PropertyArray>, internal_Tagged_c3d49<PropertyArray>>;

pub type Tagged_ReadOnly_PropertyCellHole =
    internal_Tagged_c7fbf<ReadOnly<PropertyCellHole>, internal_Tagged_c3d49<PropertyCellHole>>;

pub type Tagged_ReadOnly_RegisteredSymbolTable =
    internal_Tagged_c7fbf<ReadOnly<RegisteredSymbolTable>, internal_Tagged_c3d49<RegisteredSymbolTable>>;

pub type Tagged_ReadOnly_ScopeInfo = internal_Tagged_c7fbf<ReadOnly<ScopeInfo>, internal_Tagged_c3d49<ScopeInfo>>;

pub type Tagged_ReadOnly_SelfReferenceMarker =
    internal_Tagged_c7fbf<ReadOnly<SelfReferenceMarker>, internal_Tagged_c3d49<SelfReferenceMarker>>;

pub type Tagged_ReadOnly_StaleRegister =
    internal_Tagged_c7fbf<ReadOnly<StaleRegister>, internal_Tagged_c3d49<StaleRegister>>;

pub type Tagged_ReadOnly_String_ = internal_Tagged_c7fbf<ReadOnly<String_>, internal_Tagged_c3d49<String_>>;

pub type Tagged_ReadOnly_SwissNameDictionary =
    internal_Tagged_c7fbf<ReadOnly<SwissNameDictionary>, internal_Tagged_c3d49<SwissNameDictionary>>;

pub type Tagged_ReadOnly_Symbol = internal_Tagged_c7fbf<ReadOnly<Symbol>, internal_Tagged_c3d49<Symbol>>;

pub type Tagged_ReadOnly_TdzHole = internal_Tagged_c7fbf<ReadOnly<TdzHole>, internal_Tagged_c3d49<TdzHole>>;

pub type Tagged_ReadOnly_TerminationException =
    internal_Tagged_c7fbf<ReadOnly<TerminationException>, internal_Tagged_c3d49<TerminationException>>;

pub type Tagged_ReadOnly_TheHole = internal_Tagged_c7fbf<ReadOnly<TheHole>, internal_Tagged_c3d49<TheHole>>;

pub type Tagged_ReadOnly_True = internal_Tagged_c7fbf<ReadOnly<True>, internal_Tagged_c3d49<True>>;

pub type Tagged_ReadOnly_Undefined = internal_Tagged_c7fbf<ReadOnly<Undefined>, internal_Tagged_c3d49<Undefined>>;

pub type Tagged_ReadOnly_UninitializedHole =
    internal_Tagged_c7fbf<ReadOnly<UninitializedHole>, internal_Tagged_c3d49<UninitializedHole>>;

pub type Tagged_ReadOnly_WasmNull = internal_Tagged_c7fbf<ReadOnly<WasmNull>, internal_Tagged_c3d49<WasmNull>>;

pub type Tagged_ReadOnly_WeakArrayList =
    internal_Tagged_c7fbf<ReadOnly<WeakArrayList>, internal_Tagged_c3d49<WeakArrayList>>;

pub type Tagged_ReadOnly_WeakFixedArray =
    internal_Tagged_c7fbf<ReadOnly<WeakFixedArray>, internal_Tagged_c3d49<WeakFixedArray>>;

impl Tagged_ReadOnly_Boolean {
    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn internal_new_T_824_9c2c7<T: Copy>(
        other: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T>>,
    ) -> Self {
        Self {
            base: <internal_Tagged_c3d49<Boolean>>::internal_new_T_768_ad19d::<T>(other),
            _of: std::marker::PhantomData,
        }
    }
}

impl Tagged_ReadOnly_HeapObject {
    #[inline(always)]
    pub unsafe fn internal_new_T_824_fd7ab<T: Copy>(
        other: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T>>,
    ) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }
}

impl<T: Copy> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T>> {
    #[inline(always)]
    pub unsafe fn internal_new_usize_44dd9(ptr: usize) -> Self {
        Self { base: <internal_Tagged_c3d49<T>>::internal_new_usize_70aa1(ptr), _of: std::marker::PhantomData }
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
pub unsafe fn MakeWeak<T: Copy>(value: internal_Tagged_c3d49<T>) -> internal_Tagged_91371<Weak<T>> {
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
pub unsafe fn MakeStrong<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> internal_Tagged_c3d49<T> {
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    <internal_Tagged_c3d49<T>>::internal_new_usize_70aa1(
        value.base.base.ptr() & (!kWeakHeapObjectTag | kHeapObjectTag) as usize,
    )
}
