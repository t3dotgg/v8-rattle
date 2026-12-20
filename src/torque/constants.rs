// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/constants.h

use crate::lib::string::{CharTraitsI8, add_str, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::torque::copies::lib::string_view::eq;

pub static CONSTEXPR_TYPE_PREFIX: rt::Const<*const i8> = rt::Const::new(c"constexpr ".as_ptr());

pub static NEVER_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"never".as_ptr());

pub static CONSTEXPR_BOOL_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"constexpr bool".as_ptr());

pub static CONSTEXPR_STRING_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"constexpr string".as_ptr());

pub static CONSTEXPR_INSTANCE_TYPE_TYPE_STRING: rt::Const<*const i8> =
    rt::Const::new(c"constexpr InstanceType".as_ptr());

pub static BOOL_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"bool".as_ptr());

pub static VOID_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"void".as_ptr());

pub static ARGUMENTS_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"Arguments".as_ptr());

pub static CONTEXT_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"Context".as_ptr());

pub static NO_CONTEXT_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"NoContext".as_ptr());

pub static NATIVE_CONTEXT_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"NativeContext".as_ptr());

pub static JS_FUNCTION_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"JSFunction".as_ptr());

pub static OBJECT_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"Object".as_ptr());

pub static HEAP_OBJECT_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"HeapObject".as_ptr());

pub static TAGGED_ZERO_PATTERN_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"TaggedZeroPattern".as_ptr());

pub static JSANY_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"JSAny".as_ptr());

pub static JSOBJECT_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"JSObject".as_ptr());

pub static SMI_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"Smi".as_ptr());

pub static TAGGED_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"Tagged".as_ptr());

pub static STRONG_TAGGED_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"StrongTagged".as_ptr());

pub static UNINITIALIZED_HEAP_OBJECT_TYPE_STRING: rt::Const<*const i8> =
    rt::Const::new(c"UninitializedHeapObject".as_ptr());

pub static RAWPTR_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"RawPtr".as_ptr());

pub static EXTERNALPTR_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"ExternalPointer".as_ptr());

pub static CPPHEAPPTR_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"CppHeapPointer".as_ptr());

pub static TRUSTEDPTR_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"TrustedPointer".as_ptr());

pub static PROTECTEDPTR_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"ProtectedPointer".as_ptr());

pub static CONST_STRING_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"constexpr string".as_ptr());

pub static STRING_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"String".as_ptr());

pub static NUMBER_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"Number".as_ptr());

pub static BUILTIN_POINTER_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"BuiltinPtr".as_ptr());

pub static INTPTR_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"intptr".as_ptr());

pub static UINTPTR_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"uintptr".as_ptr());

pub static INT64_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"int64".as_ptr());

pub static UINT64_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"uint64".as_ptr());

pub static INT32_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"int32".as_ptr());

pub static UINT31_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"uint31".as_ptr());

pub static UINT32_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"uint32".as_ptr());

pub static INT16_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"int16".as_ptr());

pub static UINT16_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"uint16".as_ptr());

pub static INT8_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"int8".as_ptr());

pub static UINT8_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"uint8".as_ptr());

pub static FLOAT32_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"float32".as_ptr());

pub static FLOAT64_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"float64".as_ptr());

pub static FLOAT64_OR_UNDEFINED_OR_HOLE_TYPE_STRING: rt::Const<*const i8> =
    rt::Const::new(c"float64_or_undefined_or_hole".as_ptr());

pub static CONST_INT31_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"constexpr int31".as_ptr());

pub static CONST_INT32_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"constexpr int32".as_ptr());

pub static CONST_FLOAT64_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"constexpr float64".as_ptr());

pub static INTEGER_LITERAL_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"constexpr IntegerLiteral".as_ptr());

pub static TORQUE_INTERNAL_NAMESPACE_STRING: rt::Const<*const i8> = rt::Const::new(c"torque_internal".as_ptr());

pub static MUTABLE_REFERENCE_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"MutableReference".as_ptr());

pub static CONST_REFERENCE_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"ConstReference".as_ptr());

pub static MUTABLE_SLICE_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"MutableSlice".as_ptr());

pub static CONST_SLICE_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"ConstSlice".as_ptr());

pub static WEAK_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"Weak".as_ptr());

pub static SMI_TAGGED_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"SmiTagged".as_ptr());

pub static LAZY_TYPE_STRING: rt::Const<*const i8> = rt::Const::new(c"Lazy".as_ptr());

pub static GENERIC_TYPE_INSTANTIATION_NAMESPACE_STRING: rt::Const<*const i8> =
    rt::Const::new(c"_generic_type_instantiation_namespace".as_ptr());

pub static STATIC_ASSERT_MACRO_STRING: rt::Const<*const i8> = rt::Const::new(c"StaticAssert".as_ptr());

pub static ANNOTATION_ABSTRACT: rt::Const<*const i8> = rt::Const::new(c"@abstract".as_ptr());

pub static ANNOTATION_HAS_SAME_INSTANCE_TYPE_AS_PARENT: rt::Const<*const i8> =
    rt::Const::new(c"@hasSameInstanceTypeAsParent".as_ptr());

pub static ANNOTATION_DO_NOT_GENERATE_CPP_CLASS: rt::Const<*const i8> =
    rt::Const::new(c"@doNotGenerateCppClass".as_ptr());

pub static ANNOTATION_DO_NOT_GENERATE_INSTANCE_TYPE_CHECK: rt::Const<*const i8> =
    rt::Const::new(c"@doNotGenerateInstanceTypeCheck".as_ptr());

pub static ANNOTATION_CUSTOM_MAP: rt::Const<*const i8> = rt::Const::new(c"@customMap".as_ptr());

pub static ANNOTATION_CUSTOM_CPP_CLASS: rt::Const<*const i8> = rt::Const::new(c"@customCppClass".as_ptr());

pub static ANNOTATION_HIGHEST_INSTANCE_TYPE_WITHIN_PARENT: rt::Const<*const i8> =
    rt::Const::new(c"@highestInstanceTypeWithinParentClassRange".as_ptr());

pub static ANNOTATION_LOWEST_INSTANCE_TYPE_WITHIN_PARENT: rt::Const<*const i8> =
    rt::Const::new(c"@lowestInstanceTypeWithinParentClassRange".as_ptr());

pub static ANNOTATION_RESERVE_BITS_IN_INSTANCE_TYPE: rt::Const<*const i8> =
    rt::Const::new(c"@reserveBitsInInstanceType".as_ptr());

pub static ANNOTATION_INSTANCE_TYPE_VALUE: rt::Const<*const i8> =
    rt::Const::new(c"@apiExposedInstanceTypeValue".as_ptr());

pub static ANNOTATION_IF: rt::Const<*const i8> = rt::Const::new(c"@if".as_ptr());

pub static ANNOTATION_IFNOT: rt::Const<*const i8> = rt::Const::new(c"@ifnot".as_ptr());

pub static ANNOTATION_EXPORT: rt::Const<*const i8> = rt::Const::new(c"@export".as_ptr());

pub static ANNOTATION_DO_NOT_GENERATE_CAST: rt::Const<*const i8> = rt::Const::new(c"@doNotGenerateCast".as_ptr());

pub static ANNOTATION_USE_PARENT_TYPE_CHECKER: rt::Const<*const i8> = rt::Const::new(c"@useParentTypeChecker".as_ptr());

pub static ANNOTATION_CPP_OBJECT_LAYOUT_DEFINITION: rt::Const<*const i8> =
    rt::Const::new(c"@cppObjectLayoutDefinition".as_ptr());

/// The C++ scope where the hand-written counterpart of a `bitfield struct`'s
/// `base::BitField<...>` typedefs lives, e.g. "JSPromise" or "Map::Bits1".
/// When present, Torque emits drift-detection static_asserts into the per-file
/// <name>-tq.cc.
pub static ANNOTATION_CPP_SCOPE: rt::Const<*const i8> = rt::Const::new(c"@cppScope".as_ptr());

pub static ANNOTATION_SAME_ENUM_VALUE_AS: rt::Const<*const i8> = rt::Const::new(c"@sameEnumValueAs".as_ptr());

/// Generate C++ accessors with relaxed store semantics.
/// Weak<T> and Tagged<MaybeObject> fields always use relaxed store.
pub static ANNOTATION_CPP_RELAXED_STORE: rt::Const<*const i8> = rt::Const::new(c"@cppRelaxedStore".as_ptr());

/// Generate C++ accessors with relaxed load semantics.
pub static ANNOTATION_CPP_RELAXED_LOAD: rt::Const<*const i8> = rt::Const::new(c"@cppRelaxedLoad".as_ptr());

/// Generate C++ accessors with release store semantics.
pub static ANNOTATION_CPP_RELEASE_STORE: rt::Const<*const i8> = rt::Const::new(c"@cppReleaseStore".as_ptr());

/// Generate C++ accessors with acquire load semantics.
pub static ANNOTATION_CPP_ACQUIRE_LOAD: rt::Const<*const i8> = rt::Const::new(c"@cppAcquireLoad".as_ptr());

/// Generate BodyDescriptor using iterate_custom_weak_pointers.
pub static ANNOTATION_CUSTOM_WEAK_MARKING: rt::Const<*const i8> = rt::Const::new(c"@customWeakMarking".as_ptr());

/// Do not generate an interface descriptor for this builtin.
pub static ANNOTATION_CUSTOM_INTERFACE_DESCRIPTOR: rt::Const<*const i8> =
    rt::Const::new(c"@customInterfaceDescriptor".as_ptr());

/// Automatically generates a call to IncrementUseCounter at the start of a
/// builtin.
pub static ANNOTATION_INCREMENT_USE_COUNTER: rt::Const<*const i8> = rt::Const::new(c"@incrementUseCounter".as_ptr());

pub static ANNOTATION_SUPPORTS_TSA: rt::Const<*const i8> = rt::Const::new(c"@supportsTSA".as_ptr());

#[inline]
pub unsafe fn is_constexpr_name(name: basic_string_view<i8, CharTraitsI8>) -> bool {
    eq(name.substr(0, 10), basic_string_view::<i8, CharTraitsI8>::from_s_i8(*CONSTEXPR_TYPE_PREFIX.p()))
}

#[inline]
pub unsafe fn get_non_constexpr_name(ret: *mut basic_string<i8>, name: *const basic_string<i8>) {
    if !is_constexpr_name(<basic_string<i8>>::to_string_view(name)) {
        <basic_string<i8>>::construct_copy(ret, name);
        return;
    }
    <basic_string<i8>>::substr(ret, name, 10, usize::MAX);
}

#[inline]
pub unsafe fn get_constexpr_name(ret: *mut basic_string<i8>, name: *const basic_string<i8>) {
    if is_constexpr_name(<basic_string<i8>>::to_string_view(name)) {
        <basic_string<i8>>::construct_copy(ret, name);
        return;
    }
    add_str(ret, *CONSTEXPR_TYPE_PREFIX.p(), name);
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AbstractTypeFlag {
    None = 0,
    Transient = 1 << 0,
    Constexpr = 1 << 1,
    UseParentTypeChecker = 1 << 2,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ClassFlag {
    None = 0,
    Extern = 1 << 0,
    Transient = 1 << 1,
    Abstract = 1 << 2,
    IsShape = 1 << 3,
    HasSameInstanceTypeAsParent = 1 << 4,
    GenerateCppClassDefinitions = 1 << 5,
    HighestInstanceTypeWithinParent = 1 << 6,
    LowestInstanceTypeWithinParent = 1 << 7,
    UndefinedLayout = 1 << 8,
    Export = 1 << 9,
    DoNotGenerateCast = 1 << 10,
    DoNotGenerateInstanceTypeCheck = 1 << 11,
    CppObjectLayoutDefinition = 1 << 12,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StructFlag {
    None = 0,
    Export = 1 << 0,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FieldSynchronization {
    None,
    Relaxed,
    AcquireRelease,
}
