// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged.h

use crate::include::v8_maybe;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, Internals, NULL_ADDRESS, SMI_TAG_SIZE, WEAK_HEAP_OBJECT_TAG};
use crate::src::api::api;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::objects::casting;
use crate::src::objects::api_callbacks::InterceptorInfo;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::NewAbstractCode;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::dictionary::NumberDictionary;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{HashTableHole, Hole, TheHole};
use crate::src::objects::js_array_buffer::JSArrayBufferView;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::literal_objects::PrototypeSharedClosureInfo;
use crate::src::objects::map::Map;
use crate::src::objects::module::{InState_2, ModuleStatus};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::{InterpreterData, UncompiledDataWithPreparseData};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::struct_::Tuple2;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{
    HeapObjectReference, MaybeObject, Union, Union3, Union4, UnionStringMap, UnionTransitionArray,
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

rt::forward!(TaggedObject as casting::New<usize>: new(o: usize) -> Self = Self::with_o);
rt::forward!(TaggedObject as v8_maybe::New: new() -> Self = Self::new);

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
        Self { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::new() }
    }

    #[inline(always)]
    pub unsafe fn with_ptr(ptr: usize) -> Self {
        Self { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::with_ptr(ptr) }
    }

    #[inline(always)]
    pub unsafe fn value(self) -> i32 { Internals::smi_value(self.base.ptr()) }
}

rt::forward!(TaggedSmi as v8_maybe::New: new() -> Self = Self::new);
rt::forward!(TaggedSmi as casting::New<usize>: new(ptr: usize) -> Self = Self::with_ptr);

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

rt::forward!(TaggedTaggedIndex as casting::New<usize>: new(ptr: usize) -> Self = Self::new);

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
        Self { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::new() }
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

rt::forward!(TaggedHeapObject as v8_maybe::New: new() -> Self = Self::new);
rt::forward!(TaggedHeapObject as NewAbstractCode<HeapObject>: new(ptr: *const HeapObject) -> Self = Self::from_heap_object);
rt::forward!(TaggedHeapObject as casting::New<usize>: new(ptr: usize) -> Self = Self::with_ptr);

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
rt::forward!(TaggedHeapObjectWeak as api::New<TaggedClearedWeakValue, ClearedWeakValue>: new(other: TaggedClearedWeakValue) -> Self = Self::from_cleared_weak_value);

impl<T: Copy> api::New<TaggedWeak<Weak<T>>, Weak<T>> for TaggedHeapObjectWeak {
    #[inline(always)]
    unsafe fn new(other: TaggedWeak<Weak<T>>) -> Self { TaggedHeapObjectWeak::new::<T>(other) }
}

rt::forward!(TaggedHeapObjectWeak as casting::New<usize>: new(ptr: usize) -> Self = Self::from_usize);

/// Generic Tagged<T> for Unions. This doesn't allow direct access to the object,
/// aside from casting.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedUnion<T, U = TaggedHeapObject> {
    pub base: U,
    pub _of: std::marker::PhantomData<T>,
}

pub type TaggedUnionInterpreterData =
    TaggedUnion<Union4<BytecodeArray, InterpreterData, Code, UncompiledDataWithPreparseData>>;

pub type TaggedUnionByteArrayWeakUnion =
    TaggedUnion<Union<FixedArray, Weak<ByteArray>>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedUnionFixedArrayWeakFixedArray =
    TaggedUnion<Union<FixedArray, Weak<FixedArray>>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedUnionMapJSReceiver = TaggedUnion<Union4<JSReceiver, Map, Tuple2, TheHole>>;

pub type TaggedUnionMapWeak =
    TaggedUnion<Union<Null, Weak<Map>>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedUnionByteArrayWeakReadOnly = TaggedUnion<
    Union<ReadOnly<FixedArray>, Weak<ByteArray>>,
    TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
>;

pub type TaggedUnionCell = TaggedUnion<
    Union3<Smi, Cell, Weak<JSArrayBufferView>>,
    TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
>;

pub type TaggedUnionFixedArray = TaggedUnion<Union3<Smi, FixedArray, Undefined>, TaggedObject>;

pub type TaggedUnionForeign = TaggedUnion<Union3<Smi, Foreign, Undefined>, TaggedObject>;

pub type TaggedUnionHeapNumber = TaggedUnion<Union4<Smi, HeapNumber, BigInt, Undefined>, TaggedObject>;

pub type TaggedUnionInterceptorInfo = TaggedUnion<Union3<Smi, InterceptorInfo, Undefined>, TaggedObject>;

pub type TaggedUnionInternalizedString = TaggedUnion<Union3<Smi, InternalizedString, HeapNumber>, TaggedObject>;

pub type TaggedUnionMapSmi =
    TaggedUnion<Union3<Smi, Map, Weak<Map>>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedUnionPrototypeInfo = TaggedUnion<Union3<Smi, PrototypeInfo, PrototypeSharedClosureInfo>, TaggedObject>;

pub type TaggedUnionFixedArrayReadOnly = TaggedUnion<Union<Smi, ReadOnly<FixedArray>>, TaggedObject>;

pub type TaggedUnionString = TaggedUnion<Union3<Smi, String, ScopeInfo>, TaggedObject>;

pub type TaggedUnionSwissNameDictionary =
    TaggedUnion<Union4<Smi, SwissNameDictionary, FixedArrayBase, PropertyArray>, TaggedObject>;

pub type TaggedUnionTrustedObject = TaggedUnion<
    Union3<Smi, TrustedObject, Weak<TrustedObject>>,
    TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
>;

pub type TaggedUnionUndefined = TaggedUnion<Union4<Smi, Undefined, HeapNumber, BigInt>, TaggedObject>;

pub type TaggedUnionFixedArrayWeakSmi =
    TaggedUnion<Union<Smi, Weak<FixedArray>>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedUnionMapTransitionArray =
    TaggedUnion<Union3<TransitionArray, Map, Weak<Map>>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedUnionByteArray =
    TaggedUnion<Union<Weak<FixedArray>, ByteArray>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

pub type TaggedUnionByteArrayWeakWeak =
    TaggedUnion<Union<Weak<FixedArray>, Weak<ByteArray>>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;

impl<T: Copy, U: Copy> TaggedUnion<T, U> {
    #[inline(always)]
    pub unsafe fn new() -> Self
    where
        U: v8_maybe::New,
    {
        Self { base: <U as v8_maybe::New>::new(), _of: std::marker::PhantomData }
    }

    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn assign<V: Copy, U_2: Copy>(this: *mut Self, other: V) -> *mut Self
    where
        Self: api::New<V, U_2>,
    {
        *this = <Self as api::New<V, U_2>>::new(other);
        this
    }

    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn from_tagged<U_2: Copy>(other: Tagged<U_2>) -> Self
    where
        U: casting::New<usize>,
    {
        Self { base: <U as casting::New<usize>>::new(other.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_read_only<V: Copy>(other: TaggedReadOnly<ReadOnly<V>, Tagged<V>>) -> Self
    where
        U: casting::New<usize>,
    {
        Self { base: <U as casting::New<usize>>::new(other.base.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_union_2<U_2: Copy>(other: TaggedUnion<U_2>) -> Self
    where
        U: casting::New<usize>,
    {
        Self { base: <U as casting::New<usize>>::new(other.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_union<U_2: Copy>(other: TaggedUnion<U_2, TaggedObject>) -> Self
    where
        U: casting::New<usize>,
    {
        Self { base: <U as casting::New<usize>>::new(other.base.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_object(other: TaggedObject) -> Self
    where
        U: casting::New<usize>,
    {
        Self { base: <U as casting::New<usize>>::new(other.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_smi(other: TaggedSmi) -> Self
    where
        U: casting::New<usize>,
    {
        Self { base: <U as casting::New<usize>>::new(other.base.ptr()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_ptr_2(ptr: usize) -> Self
    where
        U: casting::New<usize>,
    {
        Self { base: <U as casting::New<usize>>::new(ptr), _of: std::marker::PhantomData }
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

impl TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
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

impl TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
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

impl<U_2: Copy, T: Copy, U: Copy> api::New<Tagged<U_2>, U_2> for TaggedUnion<T, U>
where
    U: casting::New<usize>,
{
    #[inline(always)]
    unsafe fn new(other: Tagged<U_2>) -> Self { TaggedUnion::<T, U>::from_tagged::<U_2>(other) }
}

impl<V: Copy, T: Copy, U: Copy> api::New<TaggedReadOnly<ReadOnly<V>, Tagged<V>>, ReadOnly<V>> for TaggedUnion<T, U>
where
    U: casting::New<usize>,
{
    #[inline(always)]
    unsafe fn new(other: TaggedReadOnly<ReadOnly<V>, Tagged<V>>) -> Self {
        TaggedUnion::<T, U>::from_tagged_read_only::<V>(other)
    }
}

impl<U_2: Copy, T: Copy, U: Copy> api::New<TaggedUnion<U_2>, U_2> for TaggedUnion<T, U>
where
    U: casting::New<usize>,
{
    #[inline(always)]
    unsafe fn new(other: TaggedUnion<U_2>) -> Self { TaggedUnion::<T, U>::from_tagged_union_2::<U_2>(other) }
}

impl<T: Copy> api::New<TaggedClearedWeakValue, ClearedWeakValue>
    for TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn new(other: TaggedClearedWeakValue) -> Self {
        TaggedUnion::<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_cleared_weak_value(
            other,
        )
    }
}

impl<U: Copy, T: Copy> api::New<TaggedWeak<Weak<U>>, Weak<U>>
    for TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn new(other: TaggedWeak<Weak<U>>) -> Self {
        TaggedUnion::<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<U>(other)
    }
}

impl<T: Copy, U: Copy> api::New<TaggedObject, Object> for TaggedUnion<T, U>
where
    U: casting::New<usize>,
{
    #[inline(always)]
    unsafe fn new(other: TaggedObject) -> Self { TaggedUnion::<T, U>::from_tagged_object(other) }
}

impl<T: Copy, U: Copy> api::New<TaggedSmi, Smi> for TaggedUnion<T, U>
where
    U: casting::New<usize>,
{
    #[inline(always)]
    unsafe fn new(other: TaggedSmi) -> Self { TaggedUnion::<T, U>::from_tagged_smi(other) }
}

rt::forward!(TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as api::New<TaggedHeapObjectWeak, Weak<HeapObject>>: new(other: TaggedHeapObjectWeak) -> Self = TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object_weak);
rt::forward!(TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as casting::New<usize>: new(ptr: usize) -> Self = TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr);

impl<T: Copy> casting::New<usize> for TaggedUnion<T> {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { <TaggedUnion<T>>::with_ptr_2(ptr) }
}

impl<T: Copy, U: Copy> casting::New<usize>
    for TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self {
        TaggedUnion::<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr_2(ptr)
    }
}

impl<T: Copy> casting::New<usize> for TaggedUnion<T, TaggedObject> {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { TaggedUnion::<T, TaggedObject>::with_ptr_2(ptr) }
}

rt::forward!(TaggedUnionCell as casting::New<usize>: new(ptr: usize) -> Self = Self::with_ptr_2);
rt::forward!(TaggedUnion<UnionStringMap, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as casting::New<usize>: new(ptr: usize) -> Self = Self::with_ptr_2);
rt::forward!(TaggedUnion<UnionTransitionArray, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as casting::New<usize>: new(ptr: usize) -> Self = Self::with_ptr_2);
rt::forward!(TaggedUnionMapSmi as casting::New<usize>: new(ptr: usize) -> Self = Self::with_ptr_2);
rt::forward!(TaggedUnionTrustedObject as casting::New<usize>: new(ptr: usize) -> Self = Self::with_ptr_2);

/// Generic Tagged<T> for any T that is a subclass of HeapObject. There are
/// separate Tagged<T> specialaizations for T==Smi and T==Object, so we know that
/// all other Tagged<T> are definitely pointers and not Smis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged<T, U = TaggedHeapObject> {
    pub base: U,
    pub _of: std::marker::PhantomData<T>,
}

pub type TaggedSourceTextModuleLinking = Tagged<
    InState_2<
        SourceTextModule,
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
        { ModuleStatus::Evaluating as i32 },
    >,
>;

pub type TaggedSourceTextModulePreLinking = Tagged<
    InState_2<
        SourceTextModule,
        { ModuleStatus::PreLinking as i32 },
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
    >,
>;

pub type TaggedSyntheticModule = Tagged<
    InState_2<
        SyntheticModule,
        { ModuleStatus::PreLinking as i32 },
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
    >,
>;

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
        Self: api::New<U, U_2>,
    {
        *this = <Self as api::New<U, U_2>>::new(other);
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
    pub unsafe fn from_tagged_internalized_string(
        other: TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>,
    ) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_undefined(other: TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>) -> Self {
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
    pub unsafe fn assign_byte_array(
        this: *mut Self,
        other: TaggedReadOnly<ReadOnly<ByteArray>, Tagged<ByteArray>>,
    ) -> *mut Self {
        *this = Self::from_tagged_byte_array(other);
        this
    }

    #[inline(always)]
    pub unsafe fn assign_fixed_array(
        this: *mut Self,
        other: TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>>,
    ) -> *mut Self {
        *this = Self::from_tagged_fixed_array(other);
        this
    }

    #[inline(always)]
    pub unsafe fn assign_number_dictionary(
        this: *mut Self,
        other: TaggedReadOnly<ReadOnly<NumberDictionary>, Tagged<NumberDictionary>>,
    ) -> *mut Self {
        *this = Self::from_tagged_number_dictionary(other);
        this
    }

    #[inline(always)]
    pub unsafe fn from_tagged_byte_array(other: TaggedReadOnly<ReadOnly<ByteArray>, Tagged<ByteArray>>) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_fixed_array(other: TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>>) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_number_dictionary(
        other: TaggedReadOnly<ReadOnly<NumberDictionary>, Tagged<NumberDictionary>>,
    ) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }
}

impl Tagged<Boolean> {
    #[inline(always)]
    pub unsafe fn from_tagged_false(other: TaggedReadOnly<ReadOnly<False>, Tagged<False>>) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_tagged_true(other: TaggedReadOnly<ReadOnly<True>, Tagged<True>>) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }
}

impl Tagged<Hole> {
    #[inline(always)]
    pub unsafe fn from_tagged_hash_table_hole(
        other: TaggedReadOnly<ReadOnly<HashTableHole>, Tagged<HashTableHole>>,
    ) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }
}

impl Tagged<PrimitiveHeapObject> {
    #[inline(always)]
    pub unsafe fn from_tagged_null(other: TaggedReadOnly<ReadOnly<Null>, Tagged<Null>>) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }
}

impl<T: Copy, U: Copy> Tagged<T, U> {
    #[inline(always)]
    pub unsafe fn with_ptr(ptr: usize) -> Self
    where
        U: casting::New<usize>,
    {
        Self { base: <U as casting::New<usize>>::new(ptr), _of: std::marker::PhantomData }
    }
}

impl<T: Copy> v8_maybe::New for Tagged<T> {
    #[inline(always)]
    unsafe fn new() -> Self { <Tagged<T>>::new() }
}

impl<T: Copy> NewAbstractCode<T> for Tagged<T> {
    #[inline(always)]
    unsafe fn new(ptr: *const T) -> Self { <Tagged<T>>::from_ptr(ptr) }
}

impl<T: Copy> api::New<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>> for Tagged<T> {
    #[inline(always)]
    unsafe fn new(other: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> Self { <Tagged<T>>::from_tagged_read_only(other) }
}

rt::forward!(Tagged<Boolean> as New<False, ReadOnly<False>>: new(other: TaggedReadOnly<ReadOnly<False>, Tagged<False>>) -> Self = <Tagged<Boolean>>::from_tagged_false);
rt::forward!(Tagged<Boolean> as New<True, ReadOnly<True>>: new(other: TaggedReadOnly<ReadOnly<True>, Tagged<True>>) -> Self = <Tagged<Boolean>>::from_tagged_true);

impl<U: Copy, T: Copy> api::New<Tagged<U>, U> for Tagged<T> {
    #[inline(always)]
    unsafe fn new(other: Tagged<U>) -> Self { <Tagged<T>>::from_tagged::<U>(other) }
}

impl<U: Copy, T: Copy> api::New<TaggedUnion<U>, U> for Tagged<T> {
    #[inline(always)]
    unsafe fn new(other: TaggedUnion<U>) -> Self { <Tagged<T>>::from_tagged_union::<U>(other) }
}

impl<T: Copy, U: Copy> casting::New<usize> for Tagged<T, U>
where
    U: casting::New<usize>,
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

impl TaggedReadOnly<ReadOnly<Boolean>, Tagged<Boolean>> {
    /// Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn new<T: Copy>(other: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> Self
    where
        Tagged<Boolean>: New<T, ReadOnly<T>>,
    {
        Self { base: <Tagged<Boolean> as New<T, ReadOnly<T>>>::new(other), _of: std::marker::PhantomData }
    }
}

impl TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject> {
    #[inline(always)]
    pub unsafe fn new<T: Copy>(other: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> Self {
        Self { base: other.base.base, _of: std::marker::PhantomData }
    }
}

impl<T: Copy, U: Copy> TaggedReadOnly<ReadOnly<T>, U> {
    #[inline(always)]
    pub unsafe fn from_usize(ptr: usize) -> Self
    where
        U: casting::New<usize>,
    {
        Self { base: <U as casting::New<usize>>::new(ptr), _of: std::marker::PhantomData }
    }
}

pub trait New<T, U>: Sized {
    unsafe fn new(other: TaggedReadOnly<U, Tagged<T>>) -> Tagged<Boolean>;
}

impl<T: Copy> api::New<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>>
    for TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>
{
    #[inline(always)]
    unsafe fn new(other: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> Self {
        TaggedReadOnly::<ReadOnly<HeapObject>, TaggedHeapObject>::new::<T>(other)
    }
}

impl<T: Copy, U: Copy> casting::New<usize> for TaggedReadOnly<ReadOnly<T>, U>
where
    U: casting::New<usize>,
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

rt::forward!(TaggedClearedWeakValue as casting::New<usize>: new(ptr: usize) -> Self = Self::new);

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

impl<T: Copy> casting::New<usize> for TaggedWeak<Weak<T>> {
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
pub unsafe fn make_weak_null(value: TaggedReadOnly<ReadOnly<Null>, Tagged<Null>>) -> TaggedWeak<Weak<Null>> {
    TaggedWeak::<Weak<Null>>::new(value.base.base.base.ptr() | WEAK_HEAP_OBJECT_TAG as usize)
}

#[inline]
pub unsafe fn make_weak_heap_object_reference(
    value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> TaggedHeapObjectWeak {
    TaggedHeapObjectWeak::from_usize(value.base.ptr() | WEAK_HEAP_OBJECT_TAG as usize)
}

/// Convert a Smi or reference to T into a Smi or weak reference to T.
#[inline]
pub unsafe fn make_weak_or_smi(
    value: TaggedObject,
) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
    if value.base.is_smi() {
        return TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr(
            value.base.ptr(),
        );
    }
    TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr(
        value.base.ptr() | WEAK_HEAP_OBJECT_TAG as usize,
    )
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
    V: casting::New<usize>,
{
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    <V as casting::New<usize>>::new(value.base.ptr() & (!WEAK_HEAP_OBJECT_TAG | HEAP_OBJECT_TAG) as usize)
}

#[inline]
pub unsafe fn make_strong<T: Copy>(value: TaggedWeak<Weak<T>>) -> Tagged<T> {
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    <Tagged<T>>::with_ptr(value.base.base.ptr() & (!WEAK_HEAP_OBJECT_TAG | HEAP_OBJECT_TAG) as usize)
}
