// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/casting.h

use std::marker::PhantomData;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::check;
use crate::src::builtins::builtins_utils;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::handles::handles;
use crate::src::handles::handles::{
    Deref, DirectHandle, Handle, Handle_2, UncheckedCast, is_direct_handle, is_direct_handle_2,
    is_direct_handle_in_state, is_direct_handle_union, is_js_any, unchecked_cast_direct_handle,
};
use crate::src::heap::heap_layout;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    CastTraitsByteArray, CastTraitsFixedArray, CastTraitsHeapNumber, CastTraitsString, CastTraitsSymbol, HeapObject,
};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::module::{CastTraitsInState, InState, InState2, InState_2, Module, ModuleStatus};
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::{
    CastTraitsBigInt, CastTraitsBoolean, CastTraitsBytecodeArray, CastTraitsCode, CastTraitsInterpreterData,
    CastTraitsJSReceiver, CastTraitsSourceTextModule, CastTraitsUncompiledDataWithPreparseData, Object,
};
use crate::src::objects::oddball::{Boolean, CastTraitsNull, CastTraitsUndefined, Null, Undefined};
use crate::src::objects::shared_function_info::{InterpreterData, UncompiledDataWithPreparseData};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::String;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{
    ClearedWeakValue, ReadOnly, Tagged, TaggedClearedWeakValue, TaggedHeapObject, TaggedHeapObjectWeak, TaggedObject,
    TaggedReadOnly, TaggedSmi, TaggedUnion, TaggedUnionByteArray, TaggedUnionByteArrayWeakReadOnly,
    TaggedUnionByteArrayWeakUnion, TaggedUnionByteArrayWeakWeak, TaggedUnionFixedArrayWeakFixedArray,
    TaggedUnionFixedArrayWeakSmi, TaggedWeak, Weak, make_strong, make_strong_union,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{HeapObjectReference, JSAny, JSPrimitive, MaybeObject, Number, Union, Union3, Union4};
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::sandbox::outside_sandbox;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::objects::tagged;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::objects::casting::is_heap_object_weak_smi;
use rt::{Place as _, Ptr, Text as _};

/// CastTraitsImpl<T>::AllowFrom accepts any tagged source and checks membership
/// in T, including reference strength. This is what Is<T> and the Cast family
/// call. Do not specialize for object types; the primary template forwards to
/// CastTraits<T>. Only structural targets (Weak, Union, ClearedWeakValue)
/// specialize it.
///
/// The static source type is kept as narrow as possible: Tagged<Union<...>> of
/// heap objects only derives from Tagged<HeapObject>, so overload resolution
/// picks the HeapObject overload of CastTraits<T>::AllowFrom and skips the Smi
/// check.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

pub type CastTraitsImplSourceTextModuleLinking = CastTraitsImpl<
    InState_2<
        SourceTextModule,
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
        { ModuleStatus::Evaluating as i32 },
    >,
>;

pub type CastTraitsImplSourceTextModulePreLinking = CastTraitsImpl<
    InState_2<
        SourceTextModule,
        { ModuleStatus::PreLinking as i32 },
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
    >,
>;

pub type CastTraitsImplSyntheticModule = CastTraitsImpl<
    InState_2<
        SyntheticModule,
        { ModuleStatus::PreLinking as i32 },
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
    >,
>;

impl<T: Copy> CastTraitsImpl<T> {
    #[inline]
    pub unsafe fn allow_from<U: Copy, V: Copy, W: Copy>(value: U) -> bool
    where
        V: heap_layout::AllowFrom<U, W>,
    {
        <V as heap_layout::AllowFrom<U, W>>::allow_from(value)
    }

    #[inline]
    pub unsafe fn allow_from_2<U: Copy, V: Copy, W: Copy, X: Copy>(value: Tagged<U, V>) -> bool
    where
        W: heap_layout::AllowFrom<V, X>,
    {
        <W as heap_layout::AllowFrom<V, X>>::allow_from(value.base)
    }

    #[inline]
    pub unsafe fn allow_from_cleared_weak_value(value: TaggedClearedWeakValue) -> bool {
        // Always weak-tagged, and StrongOf<ClearedWeakValue> is not a strong
        // type.
        false
    }

    #[inline]
    pub unsafe fn allow_from_read_only<U: Copy, V: Copy, W: Copy>(value: TaggedReadOnly<ReadOnly<U>, Tagged<U>>) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    {
        <V as heap_layout::AllowFrom<TaggedHeapObject, W>>::allow_from(value.base.base)
    }

    #[inline]
    pub unsafe fn allow_from_heap_object_read_only_heap_object<U: Copy, V: Copy>(
        value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
    ) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    {
        <U as heap_layout::AllowFrom<TaggedHeapObject, V>>::allow_from(value.base)
    }

    #[inline]
    pub unsafe fn allow_from_smi<U: Copy, V: Copy>(value: TaggedSmi) -> bool
    where
        U: heap_layout::AllowFrom<TaggedObject, V>,
    {
        <U as heap_layout::AllowFrom<TaggedObject, V>>::allow_from(TaggedObject::from_tagged_impl(value.base))
    }

    #[inline]
    pub unsafe fn allow_from_union_tagged<U: Copy, V: Copy, W: Copy, X: Copy>(value: TaggedUnion<U, V>) -> bool
    where
        W: heap_layout::AllowFrom<V, X>,
    {
        <W as heap_layout::AllowFrom<V, X>>::allow_from(value.base)
    }

    #[inline]
    pub unsafe fn allow_from_union_union<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        V: heap_layout::AllowFrom<W, X>,
        TaggedUnion<Union<Y, Z>, W>: New<usize>,
    {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value
            .is_strong_or_smi::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>()
        {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use make_strong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        <V as heap_layout::AllowFrom<W, X>>::allow_from(
            unchecked_cast_union::<U, TaggedUnion<Union<Y, Z>, W>>(value).base,
        )
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_fixed_array<U: Copy, V: Copy>(
        value: TaggedUnionFixedArrayWeakFixedArray,
    ) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value
            .is_strong_or_smi::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>()
        {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use make_strong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        <U as heap_layout::AllowFrom<TaggedHeapObject, V>>::allow_from(
            unchecked_cast_union::<Union<FixedArray, Weak<FixedArray>>, Tagged<FixedArray>>(value).base,
        )
    }

    #[inline]
    pub unsafe fn allow_from_union_tagged_2<U: Copy, V: Copy, W: Copy, X: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        V: heap_layout::AllowFrom<W, X>,
        W: New<usize>,
    {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value
            .is_strong_or_smi::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>()
        {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use make_strong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        <V as heap_layout::AllowFrom<W, X>>::allow_from(unchecked_cast_union::<U, W>(value))
    }

    #[inline]
    pub unsafe fn allow_from_weak<U: Copy, V: Copy, W: Copy>(value: TaggedWeak<Weak<U>>) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value
            .is_strong_or_smi::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>()
        {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use make_strong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        <V as heap_layout::AllowFrom<TaggedHeapObject, W>>::allow_from(unchecked_cast_weak::<_, Tagged<U>>(value).base)
    }

    #[inline]
    pub unsafe fn allow_from_heap_object_weak_heap_object<U: Copy, V: Copy>(value: TaggedHeapObjectWeak) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value
            .is_strong_or_smi::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>()
        {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use make_strong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        <U as heap_layout::AllowFrom<TaggedHeapObject, V>>::allow_from(unchecked_cast_heap_object_weak::<
            TaggedHeapObject,
        >(value))
    }

    #[inline]
    pub unsafe fn allow_from_4<U: Copy>(value: Tagged<U>) -> bool
    where
        CastTraitsInState<T>: AllowFromModule<U>,
    {
        <CastTraitsInState<T> as AllowFromModule<U>>::allow_from(value)
    }
}

impl CastTraitsImpl<Object> {
    #[inline]
    pub unsafe fn allow_from_3<U: Copy>(value: Tagged<U>) -> bool {
        CastTraitsObject::allow_from(TaggedObject::from_tagged_impl(value.base.base))
    }

    #[inline]
    pub unsafe fn allow_from_read_only_2<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        CastTraitsObject::allow_from(TaggedObject::from_tagged_impl(value.base.base.base))
    }

    #[inline]
    pub unsafe fn allow_from_union_union_3<T: Copy>(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
        CastTraitsObject::allow_from(TaggedObject::from_tagged_impl(value.base.base))
    }

    #[inline]
    pub unsafe fn allow_from_union_union_2<T: Copy, U: Copy, V: Copy>(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value
            .is_strong_or_smi::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>()
        {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use make_strong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraitsObject::allow_from(TaggedObject::from_tagged_impl(
            unchecked_cast_union::<Union<T, U>, TaggedUnion<Union<V, ByteArray>>>(value).base.base,
        ))
    }

    #[inline]
    pub unsafe fn allow_from_weak_2<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value
            .is_strong_or_smi::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>()
        {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use make_strong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraitsObject::allow_from(TaggedObject::from_tagged_impl(
            unchecked_cast_weak::<_, Tagged<T>>(value).base.base,
        ))
    }
}

impl CastTraitsImpl<Smi> {
    #[inline]
    pub unsafe fn allow_from_union_tagged_3<U: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        // A weak-tagged word is never Smi-tagged, so no strength check needed.
        value.is_smi()
    }

    #[inline]
    pub unsafe fn allow_from_weak_2<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        // A weak-tagged word is never Smi-tagged, so no strength check needed.
        value.is_smi()
    }
}

pub trait AllowFromModule<From>: Sized {
    unsafe fn allow_from(value: Tagged<From>) -> bool;
}

impl<U: Copy, T: Copy, T_2: Copy, V: Copy, W: Copy> AllowFrom<U, T, V, W, false, (), (), (), ()> for CastTraitsImpl<T_2>
where
    V: heap_layout::AllowFrom<U, W>,
{
    #[inline(always)]
    unsafe fn allow_from(value: U) -> bool { CastTraitsImpl::<T_2>::allow_from::<U, V, W>(value) }
}

pub trait AllowFrom<T, U, V, W, const N: bool, X, Y, Z, T2>: Sized {
    unsafe fn allow_from(value: T) -> bool;
}

/// `Is<T>(value)` checks membership in T, including reference strength.
#[inline]
pub unsafe fn is<
    U_2: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    const N: bool,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
>(
    value: T,
) -> bool
where
    U: AllowFrom<T, U_2, X, Y, N, Z, T2, T2_2, T2_3>,
{
    <U as AllowFrom<T, U_2, X, Y, N, Z, T2, T2_2, T2_3>>::allow_from(value)
}

#[inline]
pub unsafe fn is_2<T_2: Copy, U: Copy, T: Copy, V: Copy, W: Copy>(value: Tagged<U, T>) -> bool
where
    V: heap_layout::AllowFrom<T, W>,
{
    CastTraitsImpl::<T_2>::allow_from_2::<_, _, V, W>(value)
}

#[inline]
pub unsafe fn is_cleared_weak_value<T: Copy>(value: TaggedClearedWeakValue) -> bool {
    CastTraitsImpl::<T>::allow_from_cleared_weak_value(value)
}

#[inline]
pub unsafe fn is_read_only<T_2: Copy, T: Copy, U: Copy, V: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    CastTraitsImpl::<T_2>::allow_from_read_only::<_, U, V>(value)
}

#[inline]
pub unsafe fn is_heap_object_read_only<T: Copy, U: Copy, V: Copy>(
    value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    CastTraitsImpl::<T>::allow_from_heap_object_read_only_heap_object::<U, V>(value)
}

#[inline]
pub unsafe fn is_smi<T: Copy, U: Copy, V: Copy>(value: TaggedSmi) -> bool
where
    U: heap_layout::AllowFrom<TaggedObject, V>,
{
    CastTraitsImpl::<T>::allow_from_smi::<U, V>(value)
}

#[inline]
pub unsafe fn is_union_tagged<T_2: Copy, U: Copy, T: Copy, V: Copy, W: Copy>(value: TaggedUnion<U, T>) -> bool
where
    V: heap_layout::AllowFrom<T, W>,
{
    CastTraitsImpl::<T_2>::allow_from_union_tagged::<_, _, V, W>(value)
}

#[inline]
pub unsafe fn is_union_union<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    V: heap_layout::AllowFrom<W, X>,
    TaggedUnion<Union<Y, Z>, W>: New<usize>,
{
    CastTraitsImpl::<T>::allow_from_union_union::<U, V, W, X, Y, Z>(value)
}

#[inline]
pub unsafe fn is_fixed_array_union<T: Copy, U: Copy, V: Copy>(value: TaggedUnionFixedArrayWeakFixedArray) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    CastTraitsImpl::<T>::allow_from_fixed_array_fixed_array::<U, V>(value)
}

#[inline]
pub unsafe fn is_union_tagged_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    V: heap_layout::AllowFrom<W, X>,
    W: New<usize>,
{
    CastTraitsImpl::<T>::allow_from_union_tagged_2::<U, V, W, X>(value)
}

#[inline]
pub unsafe fn is_weak<T_2: Copy, T: Copy, U: Copy, V: Copy>(value: TaggedWeak<Weak<T>>) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    CastTraitsImpl::<T_2>::allow_from_weak::<_, U, V>(value)
}

#[inline]
pub unsafe fn is_heap_object_weak<T: Copy, U: Copy, V: Copy>(value: TaggedHeapObjectWeak) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    CastTraitsImpl::<T>::allow_from_heap_object_weak_heap_object::<U, V>(value)
}

#[inline]
pub unsafe fn is_in_state<T: Copy, U: Copy>(value: Tagged<U>) -> bool
where
    CastTraitsInState<T>: AllowFromModule<U>,
{
    CastTraitsImpl::<T>::allow_from_4::<U>(value)
}

#[inline]
pub unsafe fn is_object<U: Copy>(value: Tagged<U>) -> bool { CastTraitsImpl::allow_from_3(value) }

#[inline]
pub unsafe fn is_read_only_object<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
    CastTraitsImpl::allow_from_read_only_2(value)
}

#[inline]
pub unsafe fn is_union_object_2<T: Copy>(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
    CastTraitsImpl::allow_from_union_union_3(value)
}

#[inline]
pub unsafe fn is_union_object<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    CastTraitsImpl::allow_from_union_union_2::<T, U, V>(value)
}

#[inline]
pub unsafe fn is_weak_object<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
    CastTraitsImpl::<Object>::allow_from_weak_2(value)
}

#[inline]
pub unsafe fn is_union_smi<U: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    CastTraitsImpl::allow_from_union_tagged_3::<U>(value)
}

#[inline]
pub unsafe fn is_weak_smi<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
    CastTraitsImpl::<Smi>::allow_from_weak_2(value)
}

#[inline]
pub unsafe fn is_union_weak_union<T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    W: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplWeak::<Weak<V>>::allow_from_union_union::<T, U, W>(value)
}

#[inline]
pub unsafe fn is_fixed_array_union_weak<T: Copy, U: Copy>(value: TaggedUnionFixedArrayWeakFixedArray) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplWeak::<Weak<T>>::allow_from_fixed_array_union::<U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_union_weak_tagged<U: Copy, T: Copy, V: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplWeak::<Weak<T>>::allow_from_union_tagged::<U, V>(value)
}

#[inline]
pub unsafe fn is_fixed_array_weak<T: Copy, U: Copy>(value: TaggedUnionByteArrayWeakWeak) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplWeak::<Weak<T>>::allow_from_fixed_array_weak::<U>(value)
}

#[inline]
pub unsafe fn is_weak_weak<T: Copy, U: Copy, V: Copy>(value: TaggedWeak<Weak<T>>) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplWeak::<Weak<U>>::allow_from_weak::<_, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_heap_object_weak_weak<T: Copy, U: Copy>(value: TaggedHeapObjectWeak) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplWeak::<Weak<T>>::allow_from_heap_object::<U>(value)
}

#[inline]
pub unsafe fn is_heap_object<T: Copy, U: Copy>(obj: Ptr<HeapObject>) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    is::<HeapObject, _, CastTraitsImpl<T>, U, (), _, U, (), _, _, _, _>(TaggedHeapObject::from_heap_object(obj))
}

pub trait AllowFromWithPage: Sized {
    unsafe fn allow_from(page: Ptr<BasePage>) -> bool;
}

/// C++ versions for `Is<T>` that accept pointers and references.
pub unsafe fn is_value<T: Copy>(value: Ptr<BasePage>) -> bool
where
    T: AllowFromWithPage,
{
    <T as AllowFromWithPage>::allow_from(value)
}

pub unsafe fn is_value_mutable_page<T: Copy>(value: Ptr<MutablePage>) -> bool
where
    T: AllowFromWithPage,
{
    <T as AllowFromWithPage>::allow_from(value.cast())
}

pub unsafe fn is_mut<T: Copy>(value: Ptr<BasePage>) -> bool
where
    T: AllowFromWithPage,
{
    is_value::<T>(value)
}

pub unsafe fn is_mut_mutable_page<T: Copy>(value: Ptr<MutablePage>) -> bool
where
    T: AllowFromWithPage,
{
    is_value_mutable_page::<T>(value)
}

impl<T: Copy, T_2: Copy> Is<T, T_2> for Ptr<BasePage>
where
    T_2: AllowFromWithPage,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_mut::<T_2>(value) }
}

impl<T: Copy, T_2: Copy> Is<T, T_2> for Ptr<MutablePage>
where
    T_2: AllowFromWithPage,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_mut_mutable_page::<T_2>(value) }
}

pub unsafe fn is_base_page<T: Copy>(value: Ptr<BasePage>) -> bool
where
    T: AllowFromWithPage,
{
    !value.is_null() && is_value::<T>(value)
}

pub unsafe fn is_base_page_mut<T: Copy>(value: Ptr<BasePage>) -> bool
where
    T: AllowFromWithPage,
{
    !value.is_null() && is_value::<T>(value)
}

/// `UncheckedCast<T>(value)` casts `value` to a tagged object of type `T`,
/// without checking the type of value.
#[inline]
pub unsafe fn unchecked_cast_2<From: Copy, T: Copy>(value: Tagged<From>) -> T
where
    T: New<usize>,
{
    <T as New<usize>>::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_heap_object<T: Copy>(value: TaggedHeapObject) -> T
where
    T: New<usize>,
{
    <T as New<usize>>::new(value.base.ptr())
}

#[inline]
pub unsafe fn unchecked_cast<T: Copy>(value: TaggedObject) -> T
where
    T: New<usize>,
{
    <T as New<usize>>::new(value.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_union_3<From: Copy, T: Copy>(value: TaggedUnion<From>) -> T
where
    T: New<usize>,
{
    <T as New<usize>>::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_union_2<From: Copy, T: Copy>(value: TaggedUnion<From, TaggedObject>) -> T
where
    T: New<usize>,
{
    <T as New<usize>>::new(value.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_cleared_weak_value<T: Copy>(value: TaggedClearedWeakValue) -> T
where
    T: New<usize>,
{
    <T as New<usize>>::new(value.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_read_only<T: Copy, U: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> U
where
    U: New<usize>,
{
    <U as New<usize>>::new(value.base.base.base.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_heap_object_read_only<T: Copy>(
    value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
) -> T
where
    T: New<usize>,
{
    <T as New<usize>>::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_smi<T: Copy>(value: TaggedSmi) -> T
where
    T: New<usize>,
{
    <T as New<usize>>::new(value.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_union<From: Copy, T: Copy>(
    value: TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> T
where
    T: New<usize>,
{
    <T as New<usize>>::new(value.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_weak<T: Copy, U: Copy>(value: TaggedWeak<Weak<T>>) -> U
where
    U: New<usize>,
{
    <U as New<usize>>::new(value.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_heap_object_weak<T: Copy>(value: TaggedHeapObjectWeak) -> T
where
    T: New<usize>,
{
    <T as New<usize>>::new(value.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_field_type<T: Copy>(value: Tagged<FieldType, TaggedObject>) -> T
where
    T: New<usize>,
{
    <T as New<usize>>::new(value.base.ptr())
}

pub trait New<T>: Sized {
    unsafe fn new(ptr: T) -> Self;
}

impl<T: Copy, U: Copy, From: Copy> UncheckedCast<T, U, From> for Tagged<From>
where
    T: New<usize>,
{
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> T { unchecked_cast_2::<From, T>(value) }
}

impl<T: Copy, U: Copy> UncheckedCast<T, U, HeapObject> for TaggedHeapObject
where
    T: New<usize>,
{
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> T { unchecked_cast_heap_object::<T>(value) }
}

impl<T: Copy, U: Copy> UncheckedCast<T, U, Object> for TaggedObject
where
    T: New<usize>,
{
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> T { unchecked_cast::<T>(value) }
}

impl<T: Copy, U: Copy, From: Copy> UncheckedCast<T, U, From> for TaggedUnion<From>
where
    T: New<usize>,
{
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> T { unchecked_cast_union_3::<From, T>(value) }
}

impl<T: Copy, U: Copy, From: Copy> UncheckedCast<T, U, From> for TaggedUnion<From, TaggedObject>
where
    T: New<usize>,
{
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> T { unchecked_cast_union_2::<From, T>(value) }
}

impl<T: Copy, U: Copy> UncheckedCast<T, U, ClearedWeakValue> for TaggedClearedWeakValue
where
    T: New<usize>,
{
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> T { unchecked_cast_cleared_weak_value::<T>(value) }
}

impl<U: Copy, T: Copy, T_2: Copy> UncheckedCast<U, T, ReadOnly<T_2>> for TaggedReadOnly<ReadOnly<T_2>, Tagged<T_2>>
where
    U: New<usize>,
{
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> U { unchecked_cast_read_only::<T_2, U>(value) }
}

impl<T: Copy, U: Copy> UncheckedCast<T, U, ReadOnly<HeapObject>>
    for TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>
where
    T: New<usize>,
{
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> T { unchecked_cast_heap_object_read_only::<T>(value) }
}

impl<T: Copy, U: Copy> UncheckedCast<T, U, Smi> for TaggedSmi
where
    T: New<usize>,
{
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> T { unchecked_cast_smi::<T>(value) }
}

impl<T: Copy, U: Copy, From: Copy> UncheckedCast<T, U, From>
    for TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
where
    T: New<usize>,
{
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> T { unchecked_cast_union::<From, T>(value) }
}

impl<U: Copy, T: Copy, T_2: Copy> UncheckedCast<U, T, Weak<T_2>> for TaggedWeak<Weak<T_2>>
where
    U: New<usize>,
{
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> U { unchecked_cast_weak::<T_2, U>(value) }
}

impl<T: Copy, U: Copy> UncheckedCast<T, U, Weak<HeapObject>> for TaggedHeapObjectWeak
where
    T: New<usize>,
{
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> T { unchecked_cast_heap_object_weak::<T>(value) }
}

impl<T: Copy, U: Copy> UncheckedCast<T, U, FieldType> for Tagged<FieldType, TaggedObject>
where
    T: New<usize>,
{
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> T { unchecked_cast_field_type::<T>(value) }
}

/// `try_cast<T>(value, &out)` casts `value` to a tagged object of type `T` and
/// writes the value to `out`, returning true if the cast succeeded and false if
/// it failed.
#[inline]
pub unsafe fn try_cast_direct_handle<
    To: Copy,
    From: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
>(
    value: DirectHandle<From, T>,
    out: Ptr<DirectHandle<To, U>>,
) -> bool
where
    W: AllowFrom<V, From, Y, Z, false, (), T2, T2_2, ()>,
    DirectHandle<From, T>: Deref<V>,
    T: UncheckedCast<U, To, From>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_direct_handle::<_, _, V, W, X, Y, Z, T2, T2_2>(value) {
        return false;
    }
    *out.m() = unchecked_cast_direct_handle(value);
    true
}

#[inline]
pub unsafe fn try_cast<
    To: Copy,
    From: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    const N: bool,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    T2_4: Copy,
>(
    value: T,
    out: Ptr<U>,
) -> bool
where
    V: AllowFrom<T, From, Y, Z, N, T2, T2_2, T2_3, T2_4>,
    T: UncheckedCast<U, To, From>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is::<From, _, V, W, X, N, Y, Z, T2, T2_2, T2_3, T2_4>(value) {
        return false;
    }
    *out.m() = <T as UncheckedCast<U, To, From>>::unchecked_cast(value);
    true
}

#[inline]
pub unsafe fn try_cast_heap_object_handle<To: Copy, T: Copy>(
    value: Handle_2<HeapObject>,
    out: Ptr<Handle_2<To>>,
) -> bool
where
    T: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !handles::is_heap_object::<To, T>(value) {
        return false;
    }
    *out.m() = handles::unchecked_cast(value);
    true
}

#[inline]
pub unsafe fn try_cast_tagged<To: Copy, From: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    value: Tagged<From, T>,
    out: Ptr<U>,
) -> bool
where
    V: heap_layout::AllowFrom<T, W>,
    Tagged<From, T>: UncheckedCast<U, To, From>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_2::<To, _, _, V, W>(value) {
        return false;
    }
    *out.m() = <Tagged<From, T> as UncheckedCast<U, To, From>>::unchecked_cast(value);
    true
}

#[inline]
pub unsafe fn try_cast_cleared_weak_value<To: Copy, T: Copy>(value: TaggedClearedWeakValue, out: Ptr<T>) -> bool
where
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_cleared_weak_value::<To>(value) {
        return false;
    }
    *out.m() = unchecked_cast_cleared_weak_value(value);
    true
}

#[inline]
pub unsafe fn try_cast_read_only<To: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
    out: Ptr<U>,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    U: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_read_only::<To, _, V, W>(value) {
        return false;
    }
    *out.m() = unchecked_cast_read_only(value);
    true
}

#[inline]
pub unsafe fn try_cast_heap_object_read_only<To: Copy, T: Copy, U: Copy, V: Copy>(
    value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
    out: Ptr<T>,
) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_heap_object_read_only::<To, U, V>(value) {
        return false;
    }
    *out.m() = unchecked_cast_heap_object_read_only(value);
    true
}

#[inline]
pub unsafe fn try_cast_smi<To: Copy, T: Copy, U: Copy, V: Copy>(value: TaggedSmi, out: Ptr<T>) -> bool
where
    U: heap_layout::AllowFrom<TaggedObject, V>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_smi::<To, U, V>(value) {
        return false;
    }
    *out.m() = unchecked_cast_smi(value);
    true
}

#[inline]
pub unsafe fn try_cast_tagged_union<To: Copy, From: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedUnion<From, T>,
    out: Ptr<U>,
) -> bool
where
    V: heap_layout::AllowFrom<T, W>,
    TaggedUnion<From, T>: UncheckedCast<U, To, From>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_union_tagged::<To, _, _, V, W>(value) {
        return false;
    }
    *out.m() = <TaggedUnion<From, T> as UncheckedCast<U, To, From>>::unchecked_cast(value);
    true
}

#[inline]
pub unsafe fn try_cast_union<To: Copy, From: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    value: TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    out: Ptr<T>,
) -> bool
where
    U: heap_layout::AllowFrom<V, W>,
    TaggedUnion<Union<X, Y>, V>: New<usize>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_union_union::<To, From, U, V, W, X, Y>(value) {
        return false;
    }
    *out.m() = unchecked_cast_union::<From, _>(value);
    true
}

#[inline]
pub unsafe fn try_cast_fixed_array_union<To: Copy, T: Copy, U: Copy, V: Copy>(
    value: TaggedUnionFixedArrayWeakFixedArray,
    out: Ptr<T>,
) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_fixed_array_union::<To, U, V>(value) {
        return false;
    }
    *out.m() = unchecked_cast_union::<Union<FixedArray, Weak<FixedArray>>, _>(value);
    true
}

#[inline]
pub unsafe fn try_cast_tagged_union_2<To: Copy, From: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    out: Ptr<T>,
) -> bool
where
    U: heap_layout::AllowFrom<V, W>,
    V: New<usize>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_union_tagged_2::<To, From, U, V, W>(value) {
        return false;
    }
    *out.m() = unchecked_cast_union::<From, _>(value);
    true
}

#[inline]
pub unsafe fn try_cast_weak<To: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedWeak<Weak<T>>,
    out: Ptr<U>,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    U: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_weak::<To, _, V, W>(value) {
        return false;
    }
    *out.m() = unchecked_cast_weak(value);
    true
}

#[inline]
pub unsafe fn try_cast_heap_object_weak<To: Copy, T: Copy, U: Copy, V: Copy>(
    value: TaggedHeapObjectWeak,
    out: Ptr<T>,
) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_heap_object_weak::<To, U, V>(value) {
        return false;
    }
    *out.m() = unchecked_cast_heap_object_weak(value);
    true
}

#[inline]
pub unsafe fn try_cast_direct_handle_union<To: Copy, From: Copy, T: Copy, U: Copy>(
    value: DirectHandle<From, Handle<From>>,
    out: Ptr<DirectHandle<To>>,
) -> bool
where
    U: heap_layout::AllowFrom<T, ()>,
    DirectHandle<From, Handle<From>>: Deref<TaggedUnion<From, T>>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_direct_handle_union::<To, _, T, U>(value) {
        return false;
    }
    *out.m() = unchecked_cast_direct_handle(value);
    true
}

#[inline]
pub unsafe fn try_cast_object<T: Copy, U: Copy, V: Copy>(value: Handle<Object>, out: Ptr<T>) -> bool
where
    U: AllowFrom<TaggedObject, Object, V, (), false, (), (), (), ()>,
    T: builtins_utils::New,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !handles::is_object::<U, V>(value) {
        return false;
    }
    *out.m() = handles::unchecked_cast_2(value);
    true
}

#[inline]
pub unsafe fn try_cast_direct_handle_2<To: Copy, From: Copy, T: Copy>(
    value: DirectHandle<From>,
    out: Ptr<DirectHandle<To>>,
) -> bool
where
    T: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_direct_handle_2::<To, _, T>(value) {
        return false;
    }
    *out.m() = unchecked_cast_direct_handle(value);
    true
}

#[inline]
pub unsafe fn try_cast_js_any<To: Copy, T: Copy>(value: Handle<JSAny>, out: Ptr<Handle_2<To>>) -> bool
where
    T: heap_layout::AllowFrom<TaggedObject, ()>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_js_any::<To, T>(value) {
        return false;
    }
    *out.m() = handles::unchecked_cast_2(value);
    true
}

#[inline]
pub unsafe fn try_cast_module_in_state<const N: i32>(
    value: Handle_2<InState<Module, N>>,
    out: Ptr<Handle_2<InState<SourceTextModule, N>>>,
) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !handles::is_in_state::<InState<SourceTextModule, N>, _>(value) {
        return false;
    }
    *out.m() = handles::unchecked_cast(value);
    true
}

#[inline]
pub unsafe fn try_cast_in_state<From: Copy>(
    value: DirectHandle<From>,
    out: Ptr<
        DirectHandle<InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>>,
    >,
) -> bool
where
    CastTraitsInState<
        InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
    >: AllowFromModule<From>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_direct_handle_in_state(value) {
        return false;
    }
    *out.m() = unchecked_cast_direct_handle(value);
    true
}

#[inline]
pub unsafe fn try_cast_tagged_object<From: Copy>(value: Tagged<From>, out: Ptr<TaggedObject>) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_object(value) {
        return false;
    }
    *out.m() = unchecked_cast_2(value);
    true
}

#[inline]
pub unsafe fn try_cast_read_only_object<T: Copy>(
    value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
    out: Ptr<TaggedObject>,
) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_read_only_object(value) {
        return false;
    }
    *out.m() = unchecked_cast_read_only(value);
    true
}

#[inline]
pub unsafe fn try_cast_union_object_2<T: Copy>(
    value: TaggedUnion<Union<T, ByteArray>>,
    out: Ptr<TaggedObject>,
) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_union_object_2(value) {
        return false;
    }
    *out.m() = unchecked_cast_union_3(value);
    true
}

#[inline]
pub unsafe fn try_cast_union_object<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    out: Ptr<TaggedObject>,
) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_union_object::<T, U, V>(value) {
        return false;
    }
    *out.m() = unchecked_cast_union::<Union<T, U>, _>(value);
    true
}

#[inline]
pub unsafe fn try_cast_weak_object<T: Copy>(value: TaggedWeak<Weak<T>>, out: Ptr<TaggedObject>) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_weak_object(value) {
        return false;
    }
    *out.m() = unchecked_cast_weak(value);
    true
}

#[inline]
pub unsafe fn try_cast_tagged_smi<From: Copy>(
    value: TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    out: Ptr<TaggedSmi>,
) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_union_smi::<From>(value) {
        return false;
    }
    *out.m() = unchecked_cast_union::<From, _>(value);
    true
}

#[inline]
pub unsafe fn try_cast_weak_smi<T: Copy>(value: TaggedWeak<Weak<T>>, out: Ptr<TaggedSmi>) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_weak_smi(value) {
        return false;
    }
    *out.m() = unchecked_cast_weak(value);
    true
}

#[inline]
pub unsafe fn try_cast_module_handle(value: Handle_2<Module>, out: Ptr<Handle_2<SourceTextModule>>) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !handles::is::<SourceTextModule, _, CastTraitsSourceTextModule>(value) {
        return false;
    }
    *out.m() = handles::unchecked_cast(value);
    true
}

#[inline]
pub unsafe fn try_cast_union_weak<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    out: Ptr<V>,
) -> bool
where
    X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    V: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_union_weak_union::<T, U, W, X>(value) {
        return false;
    }
    *out.m() = unchecked_cast_union::<Union<T, U>, _>(value);
    true
}

#[inline]
pub unsafe fn try_cast_fixed_array_union_weak<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnionFixedArrayWeakFixedArray,
    out: Ptr<T>,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_fixed_array_union_weak::<U, V>(value) {
        return false;
    }
    *out.m() = unchecked_cast_union::<Union<FixedArray, Weak<FixedArray>>, _>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn try_cast_tagged_weak<From: Copy, T: Copy, U: Copy, V: Copy>(
    value: TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    out: Ptr<T>,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_union_weak_tagged::<From, U, V>(value) {
        return false;
    }
    *out.m() = unchecked_cast_union::<From, _>(value);
    true
}

#[inline]
pub unsafe fn try_cast_fixed_array_weak<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnionByteArrayWeakWeak,
    out: Ptr<T>,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_fixed_array_weak::<U, V>(value) {
        return false;
    }
    *out.m() = unchecked_cast_union::<Union<Weak<FixedArray>, Weak<ByteArray>>, _>(value);
    true
}

#[inline]
pub unsafe fn try_cast_weak_weak<T: Copy, U: Copy, V: Copy, W: Copy>(value: TaggedWeak<Weak<T>>, out: Ptr<U>) -> bool
where
    W: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    U: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_weak_weak::<_, V, W>(value) {
        return false;
    }
    *out.m() = unchecked_cast_weak(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn try_cast_heap_object_weak_weak<T: Copy, U: Copy, V: Copy>(
    value: TaggedHeapObjectWeak,
    out: Ptr<T>,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_heap_object_weak_weak::<U, V>(value) {
        return false;
    }
    *out.m() = unchecked_cast_heap_object_weak(value);
    true
}

#[inline]
pub unsafe fn try_cast_ptr_const<Derived: Copy, T: Copy>(value: Ptr<BasePage>, out: Ptr<Ptr<Derived>>) -> bool
where
    T: AllowFromWithPage,
{
    if !is_value::<T>(value) {
        return false;
    }
    *out.m() = value.cast();
    true
}

#[inline]
pub unsafe fn try_cast_ptr<Derived: Copy, T: Copy>(value: Ptr<BasePage>, out: Ptr<Ptr<Derived>>) -> bool
where
    T: AllowFromWithPage,
{
    if !is_mut::<T>(value) {
        return false;
    }
    *out.m() = value.cast();
    true
}

#[inline]
pub unsafe fn try_cast_base_page_const<Derived: Copy, T: Copy>(value: Ptr<BasePage>, out: Ptr<Ptr<Derived>>) -> bool
where
    T: AllowFromWithPage,
{
    if !is_base_page::<T>(value) {
        return false;
    }
    *out.m() = value.cast();
    true
}

#[inline]
pub unsafe fn try_cast_base_page<Derived: Copy, T: Copy>(value: Ptr<BasePage>, out: Ptr<Ptr<Derived>>) -> bool
where
    T: AllowFromWithPage,
{
    if !is_base_page_mut::<T>(value) {
        return false;
    }
    *out.m() = value.cast();
    true
}

/// `gc_safe_cast<T>(value)` casts `object` to a tagged object of type `T` and
/// should be used when the cast can be called from within a GC. The case all
/// includes a debug check that `object` is either a tagged object of type `T`,
/// or one of few special cases possible during GC (see GCAwareObjectTypeCheck):
/// 1) `object` was already evacuated and the forwarding address refers to a
///     tagged object of type `T`.
/// 2) During Scavenger, `object` is a large object.
/// 3) During a conservative Scavenger, `object` is a pinned object.
// DCHECK(GCAwareObjectTypeCheck<T>(object, heap));
pub unsafe fn gc_safe_cast<T: Copy>(object: TaggedObject, heap: Ptr<Heap>) -> Tagged<T> { unchecked_cast(object) }

/// Check if a value holder is null -- used for Cast DCHECKs, so that null
/// handles pass the check.
#[inline]
pub unsafe fn null_or_is<T: Copy, U: Copy, V: Copy, W: Copy>(value: Tagged<U>) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_2::<T, _, _, V, W>(value)
}

#[inline]
pub unsafe fn null_or_is_cleared_weak_value<T: Copy>(value: TaggedClearedWeakValue) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_cleared_weak_value::<T>(value)
}

#[inline]
pub unsafe fn null_or_is_2<
    U_2: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    const N: bool,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
>(
    value: T,
) -> bool
where
    U: AllowFrom<T, U_2, X, Y, N, Z, T2, T2_2, T2_3>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is::<U_2, _, U, V, W, N, X, Y, Z, T2, T2_2, T2_3>(value)
}

#[inline]
pub unsafe fn null_or_is_read_only<T_2: Copy, T: Copy, U: Copy, V: Copy>(
    value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_read_only::<T_2, _, U, V>(value)
}

#[inline]
pub unsafe fn null_or_is_heap_object_read_only<T: Copy, U: Copy, V: Copy>(
    value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_heap_object_read_only::<T, U, V>(value)
}

#[inline]
pub unsafe fn null_or_is_smi<T: Copy, U: Copy, V: Copy>(value: TaggedSmi) -> bool
where
    U: heap_layout::AllowFrom<TaggedObject, V>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_smi::<T, U, V>(value)
}

#[inline]
pub unsafe fn null_or_is_union_union<T_2: Copy, U: Copy, T: Copy, V: Copy, W: Copy>(value: TaggedUnion<U, T>) -> bool
where
    V: heap_layout::AllowFrom<T, W>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_union_tagged::<T_2, _, _, V, W>(value)
}

#[inline]
pub unsafe fn null_or_is_union_union_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    V: heap_layout::AllowFrom<W, X>,
    TaggedUnion<Union<Y, Z>, W>: New<usize>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_union_union::<T, U, V, W, X, Y, Z>(value)
}

#[inline]
pub unsafe fn null_or_is_fixed_array_union<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnionFixedArrayWeakFixedArray,
) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_fixed_array_union::<T, U, V>(value)
}

#[inline]
pub unsafe fn null_or_is_union_tagged<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    V: heap_layout::AllowFrom<W, X>,
    W: New<usize>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_union_tagged_2::<T, U, V, W, X>(value)
}

#[inline]
pub unsafe fn null_or_is_weak<T_2: Copy, T: Copy, U: Copy, V: Copy>(value: TaggedWeak<Weak<T>>) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_weak::<T_2, _, U, V>(value)
}

#[inline]
pub unsafe fn null_or_is_heap_object_weak<T: Copy, U: Copy, V: Copy>(value: TaggedHeapObjectWeak) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_heap_object_weak::<T, U, V>(value)
}

#[inline]
pub unsafe fn null_or_is_object<U: Copy>(value: Tagged<U>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_object(value)
}

#[inline]
pub unsafe fn null_or_is_read_only_object<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_read_only_object(value)
}

#[inline]
pub unsafe fn null_or_is_union_object_2<T: Copy>(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_union_object_2(value)
}

#[inline]
pub unsafe fn null_or_is_union_object<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_union_object::<T, U, V>(value)
}

#[inline]
pub unsafe fn null_or_is_weak_object<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_weak_object(value)
}

#[inline]
pub unsafe fn null_or_is_union_smi<U: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_union_smi::<U>(value)
}

#[inline]
pub unsafe fn null_or_is_weak_smi<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_weak_smi(value)
}

#[inline]
pub unsafe fn null_or_is_union_weak_union<T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    W: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_union_weak_union::<T, U, V, W>(value)
}

#[inline]
pub unsafe fn null_or_is_fixed_array_union_weak<T: Copy, U: Copy>(value: TaggedUnionFixedArrayWeakFixedArray) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_fixed_array_union_weak::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn null_or_is_union_weak_tagged<U: Copy, T: Copy, V: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_union_weak_tagged::<U, T, V>(value)
}

#[inline]
pub unsafe fn null_or_is_fixed_array_weak<T: Copy, U: Copy>(value: TaggedUnionByteArrayWeakWeak) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_fixed_array_weak::<T, U>(value)
}

#[inline]
pub unsafe fn null_or_is_weak_weak<T: Copy, U: Copy, V: Copy>(value: TaggedWeak<Weak<T>>) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_weak_weak::<_, U, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn null_or_is_heap_object_weak_weak<T: Copy, U: Copy>(value: TaggedHeapObjectWeak) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_heap_object_weak_weak::<T, U>(value)
}

#[inline]
pub unsafe fn null_or_is_handle_2<T: Copy, U: Copy>(value: Handle_2<TrustedObject>) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    value.base.is_null() || handles::is::<T, _, U>(value)
}

#[inline]
pub unsafe fn null_or_is_handle<T: Copy, U: Copy>(value: Handle_2<U>) -> bool
where
    CastTraitsInState<T>: AllowFromModule<U>,
{
    value.base.is_null() || handles::is_in_state::<T, _>(value)
}

#[inline]
pub unsafe fn null_or_is_direct_handle_code(value: DirectHandle<HeapObject>) -> bool {
    value.is_null()
        || is_direct_handle::<_, _, TaggedHeapObject, CastTraitsImpl<Code>, CastTraitsCode, CastTraitsCode, (), _, _>(
            value,
        )
}

#[inline]
pub unsafe fn null_or_is_direct_handle<T: Copy, U: Copy, V: Copy>(value: DirectHandle<U>) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    value.is_null() || is_direct_handle_2::<T, _, V>(value)
}

pub unsafe fn null_or_is_value_const<T: Copy>(value: Ptr<BasePage>) -> bool
where
    T: AllowFromWithPage,
{
    is_value::<T>(value)
}

pub unsafe fn null_or_is_value<T: Copy>(value: Ptr<BasePage>) -> bool
where
    T: AllowFromWithPage,
{
    is_mut::<T>(value)
}

pub trait Is<To, T>: Sized {
    unsafe fn is(value: Self) -> bool;
}

pub unsafe fn null_or_is_ptr_const<T: Copy>(value: Ptr<BasePage>) -> bool
where
    T: AllowFromWithPage,
{
    value.is_null() || is_value::<T>(value)
}

pub unsafe fn null_or_is_ptr<Derived: Copy, Base: Copy, T: Copy>(value: Ptr<Base>) -> bool
where
    Ptr<Base>: Is<Derived, T>,
{
    value.is_null() || <Ptr<Base> as Is<Derived, T>>::is(value)
}

/// `trusted_cast<T>(value)` casts `value` to a tagged object of type `T`, only
/// doing a debug check that `value` is a tagged object of type `T`. Down-casts
/// to trusted objects are allowed for callers which already ensured their
/// correctness. Null-valued holders are allowed.
///
/// WARNING: This must NEVER be used on pointers loaded from untrusted/sandbox-
/// accessible fields, as an attacker can tamper with them and cause release-time
/// type confusion. Use sbx_cast<T> or try_cast<T> instead for those cases.
#[inline]
pub unsafe fn trusted_cast<To: Copy, From: Copy, T: Copy, U: Copy>(value: T) -> U
where
    T: UncheckedCast<U, To, From>,
{
    // Casting pointers to in-sandbox objects is allowed even with an active
    // DisallowSandboxAccess scope (as casting itself doesn't access any memory).
    // However, in debug builds the DCHECK below will need to access the Map of
    // the object, so we need to temporarily enable sandbox access. If no
    // DisallowSandboxAccess scope is active, this is a no-op.
    <T as UncheckedCast<U, To, From>>::unchecked_cast(value)
}

/// `sbx_cast<T>(value)` casts `value` to a tagged object of trusted type `T`,
/// with a sandbox-only dynamic type check ensuring that `value` is a tagged
/// object of type `T`. This is required for security when the object was
/// obtained from an untrusted source AND the TPT tag is shared among multiple
/// types (1:N mapping). Null-valued holders are allowed.
#[inline]
pub unsafe fn sbx_cast_trusted_object<To: Copy, T: Copy>(value: Handle_2<TrustedObject>) -> Handle_2<To>
where
    T: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `from` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    sbxcheck!(null_or_is_handle_2::<To, T>(value), c"NullOrIs<To>(value)");
    handles::unchecked_cast(value)
}

#[inline]
pub unsafe fn sbx_cast<To: Copy, From: Copy, T: Copy>(value: Tagged<From>) -> Tagged<To>
where
    T: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `from` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    sbxcheck!(null_or_is::<To, _, T, ()>(value), c"NullOrIs<To>(value)");
    unchecked_cast_2(value)
}

#[inline]
pub unsafe fn sbx_cast_union<To: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedUnion<Union<T, U>, V>,
) -> Tagged<To>
where
    W: heap_layout::AllowFrom<V, ()>,
    TaggedUnion<Union<T, U>, V>: UncheckedCast<Tagged<To>, To, Union<T, U>>,
{
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `from` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    sbxcheck!(null_or_is_union_union::<To, _, _, W, ()>(value), c"NullOrIs<To>(value)");
    <TaggedUnion<Union<T, U>, V> as UncheckedCast<Tagged<To>, To, Union<T, U>>>::unchecked_cast(value)
}

#[inline]
pub unsafe fn sbx_cast_direct_handle<To: Copy, From: Copy, T: Copy>(value: DirectHandle<From>) -> DirectHandle<To>
where
    T: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `from` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    sbxcheck!(null_or_is_direct_handle::<To, _, T>(value), c"NullOrIs<To>(value)");
    unchecked_cast_direct_handle(value)
}

/// `outside_sandbox_cast<T>(value)` casts `value` from an untrusted static type to
/// a tagged object of trusted type `T`, with a sandbox-only check that `value`
/// lives outside of the sandbox followed by a dynamic type check ensuring that
/// `value` is of type `T`. Null-valued holders are allowed.
#[inline]
pub unsafe fn outside_sandbox_cast_handle<To: Copy, T: Copy>(
    value: Handle_2<HeapObject>,
    loc: SourceLocation,
) -> Handle_2<To>
where
    T: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Dereference the handle before SBXCHECK's DisallowSandboxAccess scope: if
    // `value` points to an in-sandbox object, `operator*`'s slow-DCHECK
    // validation reads its in-sandbox MemoryChunk header.
    if !value.base.is_null() {
        outside_sandbox_cast::<To, T>(value.deref_heap_object());
    }
    handles::unchecked_cast(value)
}

#[inline]
pub unsafe fn outside_sandbox_cast<To: Copy, T: Copy>(value: TaggedHeapObject) -> Tagged<To>
where
    T: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Verify that `value` lives outside the sandbox before trusting its Map.
    sbxcheck!(outside_sandbox(value.base.ptr()), c"OutsideSandbox(value.ptr())");
    // DCHECK_WITH_MSG_AND_LOC(Is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    sbxcheck!(is::<HeapObject, _, CastTraitsImpl<To>, T, (), _, T, (), _, _, _, _>(value), c"Is<To>(value)");
    unchecked_cast_heap_object(value)
}

#[inline]
pub unsafe fn sbx_cast_const<Derived: Copy, T: Copy>(from: Ptr<BasePage>) -> Ptr<Derived>
where
    T: AllowFromWithPage,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    sbxcheck!(null_or_is_value_const::<T>(from), c"NullOrIs<Derived>(from)");
    from.cast()
}

#[inline]
pub unsafe fn sbx_cast_2<Derived: Copy, T: Copy>(from: Ptr<BasePage>) -> Ptr<Derived>
where
    T: AllowFromWithPage,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    sbxcheck!(null_or_is_value::<T>(from), c"NullOrIs<Derived>(from)");
    from.cast()
}

#[inline]
pub unsafe fn sbx_cast_ptr_const<Derived: Copy, T: Copy>(from: Ptr<BasePage>) -> Ptr<Derived>
where
    T: AllowFromWithPage,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    sbxcheck!(null_or_is_ptr_const::<T>(from), c"NullOrIs<Derived>(from)");
    from.cast()
}

#[inline]
pub unsafe fn sbx_cast_ptr<Derived: Copy, Base: Copy, T: Copy>(from: Ptr<Base>) -> Ptr<Derived>
where
    Ptr<Base>: Is<Derived, T>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    sbxcheck!(null_or_is_ptr::<Derived, _, T>(from), c"NullOrIs<Derived>(from)");
    from.cast()
}

/// `CheckedCast<T>(value)` casts `value` to a tagged object of type `T`,
/// with a always-on dynamic type check ensuring that `value` is a tagged object
/// of type `T`. Null-valued holders are allowed.
#[inline]
pub unsafe fn checked_cast_tagged<To: Copy, From: Copy, T: Copy, U: Copy, V: Copy>(value: Tagged<From>) -> T
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    T: New<usize>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is::<To, _, U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_2(value)
}

#[inline]
pub unsafe fn checked_cast_cleared_weak_value<To: Copy, T: Copy>(value: TaggedClearedWeakValue) -> T
where
    T: New<usize>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_cleared_weak_value::<To>(value), c"NullOrIs<To>(value)");
    unchecked_cast_cleared_weak_value(value)
}

#[inline]
pub unsafe fn checked_cast<
    To: Copy,
    From: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    const N: bool,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    T2_4: Copy,
>(
    value: T,
) -> U
where
    V: AllowFrom<T, From, Y, Z, N, T2, T2_2, T2_3, T2_4>,
    T: UncheckedCast<U, To, From>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_2::<From, _, V, W, X, N, Y, Z, T2, T2_2, T2_3, T2_4>(value), c"NullOrIs<To>(value)");
    <T as UncheckedCast<U, To, From>>::unchecked_cast(value)
}

#[inline]
pub unsafe fn checked_cast_read_only<To: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
) -> U
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    U: New<usize>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_read_only::<To, _, V, W>(value), c"NullOrIs<To>(value)");
    unchecked_cast_read_only(value)
}

#[inline]
pub unsafe fn checked_cast_heap_object_read_only<To: Copy, T: Copy, U: Copy, V: Copy>(
    value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
) -> T
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    T: New<usize>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_heap_object_read_only::<To, U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_heap_object_read_only(value)
}

#[inline]
pub unsafe fn checked_cast_smi<To: Copy, T: Copy, U: Copy, V: Copy>(value: TaggedSmi) -> T
where
    U: heap_layout::AllowFrom<TaggedObject, V>,
    T: New<usize>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_smi::<To, U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_smi(value)
}

#[inline]
pub unsafe fn checked_cast_union_2<To: Copy, From: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedUnion<From, T>,
) -> U
where
    V: heap_layout::AllowFrom<T, W>,
    TaggedUnion<From, T>: UncheckedCast<U, To, From>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_union_union::<To, _, _, V, W>(value), c"NullOrIs<To>(value)");
    <TaggedUnion<From, T> as UncheckedCast<U, To, From>>::unchecked_cast(value)
}

#[inline]
pub unsafe fn checked_cast_union<To: Copy, From: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    value: TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> T
where
    U: heap_layout::AllowFrom<V, W>,
    TaggedUnion<Union<X, Y>, V>: New<usize>,
    T: New<usize>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_union_union_2::<To, From, U, V, W, X, Y>(value), c"NullOrIs<To>(value)");
    unchecked_cast_union::<From, _>(value)
}

#[inline]
pub unsafe fn checked_cast_fixed_array_union<To: Copy, T: Copy, U: Copy, V: Copy>(
    value: TaggedUnionFixedArrayWeakFixedArray,
) -> T
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    T: New<usize>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_fixed_array_union::<To, U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_union::<Union<FixedArray, Weak<FixedArray>>, _>(value)
}

#[inline]
pub unsafe fn checked_cast_tagged_union<To: Copy, From: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> T
where
    U: heap_layout::AllowFrom<V, W>,
    V: New<usize>,
    T: New<usize>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_union_tagged::<To, From, U, V, W>(value), c"NullOrIs<To>(value)");
    unchecked_cast_union::<From, _>(value)
}

#[inline]
pub unsafe fn checked_cast_weak<To: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(value: TaggedWeak<Weak<T>>) -> U
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    U: New<usize>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_weak::<To, _, V, W>(value), c"NullOrIs<To>(value)");
    unchecked_cast_weak(value)
}

#[inline]
pub unsafe fn checked_cast_heap_object_weak<To: Copy, T: Copy, U: Copy, V: Copy>(value: TaggedHeapObjectWeak) -> T
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    T: New<usize>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_heap_object_weak::<To, U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_heap_object_weak(value)
}

#[inline]
pub unsafe fn checked_cast_heap_object_direct_handle(value: DirectHandle<HeapObject>) -> DirectHandle<Code> {
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_direct_handle_code(value), c"NullOrIs<To>(value)");
    unchecked_cast_direct_handle(value)
}

#[inline]
pub unsafe fn checked_cast_handle<To: Copy, From: Copy>(value: Handle_2<From>) -> Handle_2<To>
where
    CastTraitsInState<To>: AllowFromModule<From>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_handle::<To, _>(value), c"NullOrIs<To>(value)");
    handles::unchecked_cast(value)
}

#[inline]
pub unsafe fn checked_cast_tagged_object<From: Copy>(value: Tagged<From>) -> TaggedObject {
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_object(value), c"NullOrIs<To>(value)");
    unchecked_cast_2(value)
}

#[inline]
pub unsafe fn checked_cast_read_only_object<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> TaggedObject {
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_read_only_object(value), c"NullOrIs<To>(value)");
    unchecked_cast_read_only(value)
}

#[inline]
pub unsafe fn checked_cast_union_object_2<T: Copy>(value: TaggedUnion<Union<T, ByteArray>>) -> TaggedObject {
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_union_object_2(value), c"NullOrIs<To>(value)");
    unchecked_cast_union_3(value)
}

#[inline]
pub unsafe fn checked_cast_union_object<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> TaggedObject {
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_union_object::<T, U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_union::<Union<T, U>, _>(value)
}

#[inline]
pub unsafe fn checked_cast_weak_object<T: Copy>(value: TaggedWeak<Weak<T>>) -> TaggedObject {
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_weak_object(value), c"NullOrIs<To>(value)");
    unchecked_cast_weak(value)
}

#[inline]
pub unsafe fn checked_cast_tagged_smi<From: Copy>(
    value: TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> TaggedSmi {
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_union_smi::<From>(value), c"NullOrIs<To>(value)");
    unchecked_cast_union::<From, _>(value)
}

#[inline]
pub unsafe fn checked_cast_weak_smi<T: Copy>(value: TaggedWeak<Weak<T>>) -> TaggedSmi {
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_weak_smi(value), c"NullOrIs<To>(value)");
    unchecked_cast_weak(value)
}

#[inline]
pub unsafe fn checked_cast_union_weak<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> V
where
    X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    V: New<usize>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_union_weak_union::<T, U, W, X>(value), c"NullOrIs<To>(value)");
    unchecked_cast_union::<Union<T, U>, _>(value)
}

#[inline]
pub unsafe fn checked_cast_fixed_array_union_weak<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnionFixedArrayWeakFixedArray,
) -> T
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    T: New<usize>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_fixed_array_union_weak::<U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_union::<Union<FixedArray, Weak<FixedArray>>, _>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn checked_cast_tagged_weak<From: Copy, T: Copy, U: Copy, V: Copy>(
    value: TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> T
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    T: New<usize>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_union_weak_tagged::<From, U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_union::<From, _>(value)
}

#[inline]
pub unsafe fn checked_cast_fixed_array_weak<T: Copy, U: Copy, V: Copy>(value: TaggedUnionByteArrayWeakWeak) -> T
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    T: New<usize>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_fixed_array_weak::<U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_union::<Union<Weak<FixedArray>, Weak<ByteArray>>, _>(value)
}

#[inline]
pub unsafe fn checked_cast_weak_weak<T: Copy, U: Copy, V: Copy, W: Copy>(value: TaggedWeak<Weak<T>>) -> U
where
    W: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    U: New<usize>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_weak_weak::<_, V, W>(value), c"NullOrIs<To>(value)");
    unchecked_cast_weak(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn checked_cast_heap_object_weak_weak<T: Copy, U: Copy, V: Copy>(value: TaggedHeapObjectWeak) -> T
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    T: New<usize>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_heap_object_weak_weak::<U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_heap_object_weak(value)
}

#[inline]
pub unsafe fn checked_cast_const<Derived: Copy, T: Copy>(from: Ptr<BasePage>) -> Ptr<Derived>
where
    T: AllowFromWithPage,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_value_const::<T>(from), c"NullOrIs<Derived>(from)");
    from.cast()
}

#[inline]
pub unsafe fn checked_cast_2<Derived: Copy, T: Copy>(from: Ptr<BasePage>) -> Ptr<Derived>
where
    T: AllowFromWithPage,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_value::<T>(from), c"NullOrIs<Derived>(from)");
    from.cast()
}

#[inline]
pub unsafe fn checked_cast_base_page_const<Derived: Copy, T: Copy>(from: Ptr<BasePage>) -> Ptr<Derived>
where
    T: AllowFromWithPage,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_ptr_const::<T>(from), c"NullOrIs<Derived>(from)");
    from.cast()
}

#[inline]
pub unsafe fn checked_cast_base_page<Derived: Copy, T: Copy>(from: Ptr<BasePage>) -> Ptr<Derived>
where
    T: AllowFromWithPage,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_ptr::<Derived, _, T>(from), c"NullOrIs<Derived>(from)");
    from.cast()
}

/// `Cast<T>(value)` casts `value` to a tagged object of type `T`, with a debug
/// check that `value` is a tagged object of type `T`. Null-valued holders are
/// allowed. Down-casts to trusted objects are not allowed to prevent mistakes.
#[inline]
pub unsafe fn cast<To: Copy, From: Copy, T: Copy, U: Copy>(value: T) -> U
where
    T: UncheckedCast<U, To, From>,
{
    <T as UncheckedCast<U, To, From>>::unchecked_cast(value)
}

/// TODO(leszeks): Figure out a way to make these cast to actual pointers rather
/// than Tagged.
#[inline]
pub unsafe fn unchecked_cast_ptr<To: Copy, From: Copy, T: Copy>(value: Ptr<From>) -> Tagged<To>
where
    T: UncheckedCast<Tagged<To>, To, From> + NewAbstractCode<From>,
{
    <T as UncheckedCast<Tagged<To>, To, From>>::unchecked_cast(<T as NewAbstractCode<From>>::new(value))
}

pub trait NewAbstractCode<T>: Sized {
    unsafe fn new(ptr: Ptr<T>) -> Self;
}

#[inline]
pub unsafe fn trusted_cast_ptr<To: Copy, From: Copy, T: Copy, U: Copy>(value: Ptr<From>) -> T
where
    U: UncheckedCast<T, To, From> + NewAbstractCode<From>,
{
    trusted_cast::<To, From, _, _>(<U as NewAbstractCode<From>>::new(value))
}

#[inline]
pub unsafe fn cast_ptr<To: Copy, From: Copy, T: Copy>(value: Ptr<From>, loc: SourceLocation) -> Tagged<To>
where
    T: UncheckedCast<Tagged<To>, To, From> + NewAbstractCode<From>,
{
    cast::<To, From, T, Tagged<To>>(<T as NewAbstractCode<From>>::new(value))
}

/// Cleared references belong to every Weak<T>, irrespective of payload type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImplWeak<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> CastTraitsImplWeak<Weak<T>> {
    #[inline]
    pub unsafe fn allow_from<U: Copy, const N: bool>(value: U) -> bool {
        // A strong reference is never a Weak<T>.
        N
    }

    #[inline]
    pub unsafe fn allow_from_union_union<U: Copy, V: Copy, W: Copy>(
        value: TaggedUnion<Union<U, V>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        W: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        if value.is_cleared_weak() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        if !value.is_weak_weak() {
            return false;
        }
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which make_strong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        is_union_tagged::<T, _, _, W, ()>(make_strong_union::<
            Weak<FixedArray>,
            ByteArray,
            TaggedUnion<Union<FixedArray, ByteArray>>,
        >(unchecked_cast_union::<Union<U, V>, _>(value)))
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_union<U: Copy>(value: TaggedUnionFixedArrayWeakFixedArray) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        if value.is_cleared_weak() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        if !value.is_weak_weak() {
            return false;
        }
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which make_strong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        is_2::<T, _, _, U, ()>(make_strong(unchecked_cast_union::<
            Union<FixedArray, Weak<FixedArray>>,
            TaggedWeak<Weak<FixedArray>>,
        >(value)))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_union_tagged<U: Copy, V: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        if value.is_cleared_weak() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        if !value.is_weak_weak() {
            return false;
        }
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which make_strong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        is::<HeapObject, _, CastTraitsImpl<T>, V, (), _, V, (), _, _, _, _>(tagged::make_strong(
            unchecked_cast_union::<U, _>(value),
        ))
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_weak<U: Copy>(value: TaggedUnionByteArrayWeakWeak) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        if value.is_cleared_weak() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which make_strong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        is_union_tagged::<T, _, _, U, ()>(make_strong_union::<
            Weak<FixedArray>,
            ByteArray,
            TaggedUnion<Union<FixedArray, ByteArray>>,
        >(
            unchecked_cast_union::<Union<Weak<FixedArray>, Weak<ByteArray>>, _>(
            value,
        )
        ))
    }

    #[inline]
    pub unsafe fn allow_from_weak<U: Copy, V: Copy>(value: TaggedWeak<Weak<U>>) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        if value.is_cleared_weak() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which make_strong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        is_2::<T, _, _, V, ()>(make_strong(unchecked_cast_weak::<_, TaggedWeak<Weak<U>>>(value)))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_heap_object<U: Copy>(value: TaggedHeapObjectWeak) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        if value.is_cleared_weak() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which make_strong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        is::<HeapObject, _, CastTraitsImpl<T>, U, (), _, U, (), _, _, _, _>(tagged::make_strong(
            unchecked_cast_heap_object_weak(value),
        ))
    }
}

impl<U: Copy, T: Copy, T_2: Copy, const N: bool> AllowFrom<U, T, (), (), N, (), (), (), ()>
    for CastTraitsImplWeak<Weak<T_2>>
{
    #[inline(always)]
    unsafe fn allow_from(value: U) -> bool { CastTraitsImplWeak::<Weak<T_2>>::allow_from::<U, N>(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImplUnion<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

pub type CastTraitsImplUnionBytecodeArray =
    CastTraitsImplUnion<Union4<BytecodeArray, InterpreterData, Code, UncompiledDataWithPreparseData>>;

pub type CastTraitsImplUnionFixedArrayReadOnly = CastTraitsImplUnion<Union<ReadOnly<FixedArray>, Weak<ByteArray>>>;

pub type CastTraitsImplUnionFixedArrayWeak = CastTraitsImplUnion<Union<Weak<FixedArray>, Weak<ByteArray>>>;

impl CastTraitsImplUnionBytecodeArray {
    #[inline]
    pub unsafe fn allow_from(value: TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>) -> bool {
        is_union_tagged::<BytecodeArray, _, _, CastTraitsBytecodeArray, _>(value)
            || (is_union_tagged::<InterpreterData, _, _, CastTraitsInterpreterData, _>(value)
                || (is_union_tagged::<Code, _, _, CastTraitsCode, _>(value)
                    || is_union_tagged::<
                        UncompiledDataWithPreparseData,
                        _,
                        _,
                        CastTraitsUncompiledDataWithPreparseData,
                        _,
                    >(value)))
    }
}

impl<T: Copy, U: Copy> CastTraitsImplUnion<Union<T, U>> {
    #[inline]
    pub unsafe fn allow_from<
        U_2: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const N: bool,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
    >(
        value: V,
    ) -> bool
    where
        W: AllowFrom<V, U_2, X, Y, N, (), (), (), ()>,
        Z: AllowFrom<V, U_2, T2, T2_2, N, (), (), (), ()>,
    {
        is::<U_2, _, W, X, Y, N, X, Y, (), (), (), ()>(value)
            || is::<U_2, _, Z, T2, T2_2, N, T2, T2_2, (), (), (), ()>(value)
    }

    #[inline]
    pub unsafe fn allow_from_union_2<U_2: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        value: TaggedUnion<U_2, V>,
    ) -> bool
    where
        W: heap_layout::AllowFrom<V, X>,
        Y: heap_layout::AllowFrom<V, Z>,
    {
        is_union_tagged::<T, _, _, W, X>(value) || is_union_tagged::<U, _, _, Y, Z>(value)
    }

    #[inline]
    pub unsafe fn allow_from_tagged<U_2: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(value: Tagged<U_2>) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
        X: heap_layout::AllowFrom<TaggedHeapObject, Y>,
    {
        is_2::<T, _, _, V, W>(value) || is_2::<U, _, _, X, Y>(value)
    }

    #[inline]
    pub unsafe fn allow_from_cleared_weak_value(value: TaggedClearedWeakValue) -> bool {
        is_cleared_weak_value::<T>(value) || is_cleared_weak_value::<U>(value)
    }

    #[inline]
    pub unsafe fn allow_from_read_only<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        value: TaggedReadOnly<ReadOnly<V>, Tagged<V>>,
    ) -> bool
    where
        W: heap_layout::AllowFrom<TaggedHeapObject, X>,
        Y: heap_layout::AllowFrom<TaggedHeapObject, Z>,
    {
        is_read_only::<T, _, W, X>(value) || is_read_only::<U, _, Y, Z>(value)
    }

    #[inline]
    pub unsafe fn allow_from_heap_object_read_only<V: Copy, W: Copy, X: Copy, Y: Copy>(
        value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
    ) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
        X: heap_layout::AllowFrom<TaggedHeapObject, Y>,
    {
        is_heap_object_read_only::<T, V, W>(value) || is_heap_object_read_only::<U, X, Y>(value)
    }

    #[inline]
    pub unsafe fn allow_from_smi_tagged<V: Copy, W: Copy, X: Copy, Y: Copy>(value: TaggedSmi) -> bool
    where
        V: heap_layout::AllowFrom<TaggedObject, W>,
        X: heap_layout::AllowFrom<TaggedObject, Y>,
    {
        is_smi::<T, V, W>(value) || is_smi::<U, X, Y>(value)
    }
}

impl<T: Copy> CastTraitsImplUnion<Union<T, ByteArray>> {
    #[inline]
    pub unsafe fn allow_from_union_3<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        value: TaggedUnion<Union<U, V>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        W: heap_layout::AllowFrom<X, Y>,
        TaggedUnion<Union<Z, T2>, X>: New<usize>,
        CastTraitsByteArray: heap_layout::AllowFrom<X, ()>,
    {
        is_union_union::<T, Union<U, V>, W, X, Y, Z, T2>(value)
            || is_union_union::<ByteArray, Union<U, V>, CastTraitsByteArray, X, (), Z, T2>(value)
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_union_2<U: Copy, V: Copy>(value: TaggedUnionFixedArrayWeakFixedArray) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    {
        is_fixed_array_union::<T, U, V>(value) || is_fixed_array_union::<ByteArray, CastTraitsByteArray, ()>(value)
    }

    #[inline]
    pub unsafe fn allow_from_tagged_union_2<U: Copy, V: Copy, W: Copy, X: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        V: heap_layout::AllowFrom<W, X>,
        W: New<usize>,
        CastTraitsByteArray: heap_layout::AllowFrom<W, ()>,
    {
        is_union_tagged_2::<T, U, V, W, X>(value)
            || is_union_tagged_2::<ByteArray, U, CastTraitsByteArray, W, ()>(value)
    }

    #[inline]
    pub unsafe fn allow_from_weak_2<U: Copy, V: Copy, W: Copy>(value: TaggedWeak<Weak<U>>) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    {
        is_weak::<T, _, V, W>(value) || is_weak::<ByteArray, U, CastTraitsByteArray, ()>(value)
    }

    #[inline]
    pub unsafe fn allow_from_heap_object_weak_2<U: Copy, V: Copy>(value: TaggedHeapObjectWeak) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    {
        is_heap_object_weak::<T, U, V>(value) || is_heap_object_weak::<ByteArray, CastTraitsByteArray, ()>(value)
    }
}

impl<T: Copy, U: Copy> CastTraitsImplUnion<Union<T, Weak<U>>> {
    #[inline]
    pub unsafe fn allow_from_tagged_2<U_2: Copy, V: Copy, W: Copy>(value: Tagged<U_2>) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    {
        is_2::<T, _, _, V, W>(value)
            || is::<U_2, _, CastTraitsImplWeak<Weak<U>>, (), (), false, _, _, _, _, _, _>(value)
    }

    #[inline]
    pub unsafe fn allow_from_cleared_weak_value_2(value: TaggedClearedWeakValue) -> bool {
        is_cleared_weak_value::<T>(value)
            || is::<ClearedWeakValue, _, CastTraitsImplWeak<Weak<U>>, (), (), true, _, _, _, _, _, _>(value)
    }

    #[inline]
    pub unsafe fn allow_from_read_only_2<V: Copy, W: Copy, X: Copy>(
        value: TaggedReadOnly<ReadOnly<V>, Tagged<V>>,
    ) -> bool
    where
        W: heap_layout::AllowFrom<TaggedHeapObject, X>,
    {
        is_read_only::<T, _, W, X>(value)
            || is::<ReadOnly<V>, _, CastTraitsImplWeak<Weak<U>>, (), (), false, _, _, _, _, _, _>(value)
    }

    #[inline]
    pub unsafe fn allow_from_heap_object_read_only_2<V: Copy, W: Copy>(
        value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
    ) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    {
        is_heap_object_read_only::<T, V, W>(value)
            || is::<ReadOnly<HeapObject>, _, CastTraitsImplWeak<Weak<U>>, (), (), false, _, _, _, _, _, _>(value)
    }

    #[inline]
    pub unsafe fn allow_from_smi_tagged_2<V: Copy, W: Copy>(value: TaggedSmi) -> bool
    where
        V: heap_layout::AllowFrom<TaggedObject, W>,
    {
        is_smi::<T, V, W>(value) || is::<Smi, _, CastTraitsImplWeak<Weak<U>>, (), (), false, _, _, _, _, _, _>(value)
    }

    #[inline]
    pub unsafe fn allow_from_union_3<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        value: TaggedUnion<Union<V, W>, X>,
    ) -> bool
    where
        Y: heap_layout::AllowFrom<X, Z>,
    {
        is_union_tagged::<T, _, _, Y, Z>(value)
            || is::<Union<V, W>, _, CastTraitsImplWeak<Weak<U>>, (), (), false, _, _, _, _, _, _>(value)
    }

    #[inline]
    pub unsafe fn allow_from_union_4<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        value: TaggedUnion<Union<V, W>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        X: heap_layout::AllowFrom<TaggedHeapObject, Y>,
        T2: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        is_union_union::<T, Union<V, W>, X, TaggedHeapObject, Y, Z, ByteArray>(value)
            || is_union_weak_union::<V, W, U, T2>(value)
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_union_2<V: Copy, W: Copy, X: Copy>(
        value: TaggedUnionFixedArrayWeakFixedArray,
    ) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
        X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        is_fixed_array_union::<T, V, W>(value) || is_fixed_array_union_weak::<U, X>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_tagged_union_2<U_2: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        value: TaggedUnion<U_2, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        V: heap_layout::AllowFrom<W, X>,
        W: New<usize>,
        Y: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        is_union_tagged_2::<T, U_2, V, W, X>(value) || is_union_weak_tagged::<U_2, U, Y>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_smi_union_tagged<V: Copy, W: Copy, X: Copy>(value: TaggedUnionFixedArrayWeakSmi) -> bool
    where
        V: heap_layout::AllowFrom<TaggedObject, W>,
        X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        is_union_union::<T, Union<Smi, Weak<FixedArray>>, V, TaggedObject, W, Smi, FixedArray>(value)
            || is_union_weak_tagged::<Union<Smi, Weak<FixedArray>>, U, X>(value)
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_weak_tagged<V: Copy, W: Copy, X: Copy>(
        value: TaggedUnionByteArrayWeakWeak,
    ) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
        X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        is_union_union::<T, Union<Weak<FixedArray>, Weak<ByteArray>>, V, TaggedHeapObject, W, FixedArray, ByteArray>(
            value,
        ) || is_fixed_array_weak::<U, X>(value)
    }

    #[inline]
    pub unsafe fn allow_from_weak_2<V: Copy, W: Copy, X: Copy, Y: Copy>(value: TaggedWeak<Weak<V>>) -> bool
    where
        W: heap_layout::AllowFrom<TaggedHeapObject, X>,
        Y: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        is_weak::<T, _, W, X>(value) || is_weak_weak::<_, U, Y>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_heap_object_weak_2<V: Copy, W: Copy, X: Copy>(value: TaggedHeapObjectWeak) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
        X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        is_heap_object_weak::<T, V, W>(value) || is_heap_object_weak_weak::<U, X>(value)
    }
}

impl<T: Copy> CastTraitsImplUnion<Union<Smi, T>> {
    #[inline]
    pub unsafe fn allow_from_union<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        value: TaggedUnion<Union<U, V>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        W: heap_layout::AllowFrom<X, Y>,
        TaggedUnion<Union<Z, T2>, X>: New<usize>,
    {
        is_union_smi::<Union<U, V>>(value) || is_union_union::<T, Union<U, V>, W, X, Y, Z, T2>(value)
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_union<U: Copy, V: Copy>(value: TaggedUnionFixedArrayWeakFixedArray) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    {
        is_union_smi::<Union<FixedArray, Weak<FixedArray>>>(value) || is_fixed_array_union::<T, U, V>(value)
    }

    #[inline]
    pub unsafe fn allow_from_tagged_union<U: Copy, V: Copy, W: Copy, X: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        V: heap_layout::AllowFrom<W, X>,
        W: New<usize>,
    {
        is_union_smi::<U>(value) || is_union_tagged_2::<T, U, V, W, X>(value)
    }

    #[inline]
    pub unsafe fn allow_from_weak<U: Copy, V: Copy, W: Copy>(value: TaggedWeak<Weak<U>>) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    {
        is_weak_smi(value) || is_weak::<T, _, V, W>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_heap_object_weak<U: Copy, V: Copy>(value: TaggedHeapObjectWeak) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    {
        is_heap_object_weak_smi(value) || is_heap_object_weak::<T, U, V>(value)
    }
}

impl CastTraitsImplUnion<JSAny> {
    #[inline]
    pub unsafe fn allow_from_tagged_2<U: Copy>(value: Tagged<U>) -> bool {
        is_2::<Smi, _, _, CastTraitsSmi, _>(value)
            || (is_2::<HeapNumber, _, _, CastTraitsHeapNumber, _>(value)
                || (is_2::<BigInt, _, _, CastTraitsBigInt, _>(value)
                    || (is_2::<String, _, _, CastTraitsString, _>(value)
                        || (is_2::<Symbol, _, _, CastTraitsSymbol, _>(value)
                            || (is_2::<Boolean, _, _, CastTraitsBoolean, _>(value)
                                || (is_2::<Null, _, _, CastTraitsNull, _>(value)
                                    || (is_2::<Undefined, _, _, CastTraitsUndefined, _>(value)
                                        || is_2::<JSReceiver, _, _, CastTraitsJSReceiver, _>(value))))))))
    }

    #[inline]
    pub unsafe fn allow_from_tagged<U: Copy, T: Copy>(value: T) -> bool
    where
        CastTraitsSmi: heap_layout::AllowFrom<T, ()>,
        CastTraitsHeapNumber: heap_layout::AllowFrom<T, ()>,
        CastTraitsBigInt: heap_layout::AllowFrom<T, ()>,
        CastTraitsString: heap_layout::AllowFrom<T, ()>,
        CastTraitsSymbol: heap_layout::AllowFrom<T, ()>,
        CastTraitsBoolean: heap_layout::AllowFrom<T, ()>,
        CastTraitsNull: heap_layout::AllowFrom<T, ()>,
        CastTraitsUndefined: heap_layout::AllowFrom<T, ()>,
        CastTraitsJSReceiver: heap_layout::AllowFrom<T, ()>,
    {
        is::<U, _, CastTraitsImpl<Smi>, CastTraitsSmi, (), _, CastTraitsSmi, (), _, _, _, _>(value)
            || (is::<U, _, CastTraitsImpl<HeapNumber>, CastTraitsHeapNumber, (), _, CastTraitsHeapNumber, (), _, _, _, _>(
                value,
            ) || (is::<U, _, CastTraitsImpl<BigInt>, CastTraitsBigInt, (), _, CastTraitsBigInt, (), _, _, _, _>(
                value,
            ) || (is::<
                U,
                _,
                CastTraitsImpl<String>,
                CastTraitsString,
                (),
                _,
                CastTraitsString,
                (),
                _,
                _,
                _,
                _,
            >(value)
                || (is::<U, _, CastTraitsImpl<Symbol>, CastTraitsSymbol, (), _, CastTraitsSymbol, (), _, _, _, _>(
                    value,
                ) || (is::<
                    U,
                    _,
                    CastTraitsImpl<Boolean>,
                    CastTraitsBoolean,
                    (),
                    _,
                    CastTraitsBoolean,
                    (),
                    _,
                    _,
                    _,
                    _,
                >(value)
                    || (is::<U, _, CastTraitsImpl<Null>, CastTraitsNull, (), _, CastTraitsNull, (), _, _, _, _>(
                        value,
                    ) || (is::<
                        U,
                        _,
                        CastTraitsImpl<Undefined>,
                        CastTraitsUndefined,
                        (),
                        _,
                        CastTraitsUndefined,
                        (),
                        _,
                        _,
                        _,
                        _,
                    >(value)
                        || is::<
                            U,
                            _,
                            CastTraitsImpl<JSReceiver>,
                            CastTraitsJSReceiver,
                            (),
                            _,
                            CastTraitsJSReceiver,
                            (),
                            _,
                            _,
                            _,
                            _,
                        >(value))))))))
    }

    #[inline]
    pub unsafe fn allow_from_read_only<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        is_read_only::<Smi, _, CastTraitsSmi, _>(value)
            || (is_read_only::<HeapNumber, _, CastTraitsHeapNumber, _>(value)
                || (is_read_only::<BigInt, _, CastTraitsBigInt, _>(value)
                    || (is_read_only::<String, _, CastTraitsString, _>(value)
                        || (is_read_only::<Symbol, _, CastTraitsSymbol, _>(value)
                            || (is_read_only::<Boolean, _, CastTraitsBoolean, _>(value)
                                || (is_read_only::<Null, _, CastTraitsNull, _>(value)
                                    || (is_read_only::<Undefined, _, CastTraitsUndefined, _>(value)
                                        || is_read_only::<JSReceiver, _, CastTraitsJSReceiver, _>(value))))))))
    }

    #[inline]
    pub unsafe fn allow_from_union<T: Copy, U: Copy, V: Copy>(value: TaggedUnion<Union<T, U>, V>) -> bool
    where
        CastTraitsSmi: heap_layout::AllowFrom<V, ()>,
        CastTraitsHeapNumber: heap_layout::AllowFrom<V, ()>,
        CastTraitsBigInt: heap_layout::AllowFrom<V, ()>,
        CastTraitsString: heap_layout::AllowFrom<V, ()>,
        CastTraitsSymbol: heap_layout::AllowFrom<V, ()>,
        CastTraitsBoolean: heap_layout::AllowFrom<V, ()>,
        CastTraitsNull: heap_layout::AllowFrom<V, ()>,
        CastTraitsUndefined: heap_layout::AllowFrom<V, ()>,
        CastTraitsJSReceiver: heap_layout::AllowFrom<V, ()>,
    {
        is_union_tagged::<Smi, _, _, CastTraitsSmi, ()>(value)
            || (is_union_tagged::<HeapNumber, _, _, CastTraitsHeapNumber, ()>(value)
                || (is_union_tagged::<BigInt, _, _, CastTraitsBigInt, ()>(value)
                    || (is_union_tagged::<String, _, _, CastTraitsString, ()>(value)
                        || (is_union_tagged::<Symbol, _, _, CastTraitsSymbol, ()>(value)
                            || (is_union_tagged::<Boolean, _, _, CastTraitsBoolean, ()>(value)
                                || (is_union_tagged::<Null, _, _, CastTraitsNull, ()>(value)
                                    || (is_union_tagged::<Undefined, _, _, CastTraitsUndefined, ()>(value)
                                        || is_union_tagged::<JSReceiver, _, _, CastTraitsJSReceiver, ()>(value))))))))
    }

    #[inline]
    pub unsafe fn allow_from<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        CastTraitsHeapNumber: heap_layout::AllowFrom<V, ()>,
        TaggedUnion<Union<W, X>, V>: New<usize>,
        CastTraitsBigInt: heap_layout::AllowFrom<V, ()>,
        CastTraitsString: heap_layout::AllowFrom<V, ()>,
        CastTraitsSymbol: heap_layout::AllowFrom<V, ()>,
        CastTraitsBoolean: heap_layout::AllowFrom<V, ()>,
        CastTraitsNull: heap_layout::AllowFrom<V, ()>,
        CastTraitsUndefined: heap_layout::AllowFrom<V, ()>,
        CastTraitsJSReceiver: heap_layout::AllowFrom<V, ()>,
    {
        is_union_smi::<Union<T, U>>(value)
            || (is_union_union::<HeapNumber, Union<T, U>, CastTraitsHeapNumber, V, (), W, X>(value)
                || (is_union_union::<BigInt, Union<T, U>, CastTraitsBigInt, V, (), W, X>(value)
                    || (is_union_union::<String, Union<T, U>, CastTraitsString, V, (), W, X>(value)
                        || (is_union_union::<Symbol, Union<T, U>, CastTraitsSymbol, V, (), W, X>(value)
                            || (is_union_union::<Boolean, Union<T, U>, CastTraitsBoolean, V, (), W, X>(value)
                                || (is_union_union::<Null, Union<T, U>, CastTraitsNull, V, (), W, X>(value)
                                    || (is_union_union::<Undefined, Union<T, U>, CastTraitsUndefined, V, (), W, X>(
                                        value,
                                    ) || is_union_union::<
                                        JSReceiver,
                                        Union<T, U>,
                                        CastTraitsJSReceiver,
                                        V,
                                        (),
                                        W,
                                        X,
                                    >(value))))))))
    }

    #[inline]
    pub unsafe fn allow_from_tagged_union<U: Copy, T: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        CastTraitsHeapNumber: heap_layout::AllowFrom<T, ()>,
        T: New<usize>,
        CastTraitsBigInt: heap_layout::AllowFrom<T, ()>,
        CastTraitsString: heap_layout::AllowFrom<T, ()>,
        CastTraitsSymbol: heap_layout::AllowFrom<T, ()>,
        CastTraitsBoolean: heap_layout::AllowFrom<T, ()>,
        CastTraitsNull: heap_layout::AllowFrom<T, ()>,
        CastTraitsUndefined: heap_layout::AllowFrom<T, ()>,
        CastTraitsJSReceiver: heap_layout::AllowFrom<T, ()>,
    {
        is_union_smi::<U>(value)
            || (is_union_tagged_2::<HeapNumber, U, CastTraitsHeapNumber, T, ()>(value)
                || (is_union_tagged_2::<BigInt, U, CastTraitsBigInt, T, ()>(value)
                    || (is_union_tagged_2::<String, U, CastTraitsString, T, ()>(value)
                        || (is_union_tagged_2::<Symbol, U, CastTraitsSymbol, T, ()>(value)
                            || (is_union_tagged_2::<Boolean, U, CastTraitsBoolean, T, ()>(value)
                                || (is_union_tagged_2::<Null, U, CastTraitsNull, T, ()>(value)
                                    || (is_union_tagged_2::<Undefined, U, CastTraitsUndefined, T, ()>(value)
                                        || is_union_tagged_2::<JSReceiver, U, CastTraitsJSReceiver, T, ()>(value))))))))
    }

    #[inline]
    pub unsafe fn allow_from_weak<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
        is_weak_smi(value)
            || (is_weak::<HeapNumber, _, CastTraitsHeapNumber, _>(value)
                || (is_weak::<BigInt, _, CastTraitsBigInt, _>(value)
                    || (is_weak::<String, _, CastTraitsString, _>(value)
                        || (is_weak::<Symbol, _, CastTraitsSymbol, _>(value)
                            || (is_weak::<Boolean, _, CastTraitsBoolean, _>(value)
                                || (is_weak::<Null, _, CastTraitsNull, _>(value)
                                    || (is_weak::<Undefined, _, CastTraitsUndefined, _>(value)
                                        || is_weak::<JSReceiver, _, CastTraitsJSReceiver, _>(value))))))))
    }
}

impl CastTraitsImplUnion<JSPrimitive> {
    #[inline]
    pub unsafe fn allow_from_tagged_2<U: Copy>(value: Tagged<U>) -> bool {
        is_2::<Smi, _, _, CastTraitsSmi, _>(value)
            || (is_2::<HeapNumber, _, _, CastTraitsHeapNumber, _>(value)
                || (is_2::<BigInt, _, _, CastTraitsBigInt, _>(value)
                    || (is_2::<String, _, _, CastTraitsString, _>(value)
                        || (is_2::<Symbol, _, _, CastTraitsSymbol, _>(value)
                            || (is_2::<Boolean, _, _, CastTraitsBoolean, _>(value)
                                || (is_2::<Null, _, _, CastTraitsNull, _>(value)
                                    || is_2::<Undefined, _, _, CastTraitsUndefined, _>(value)))))))
    }

    #[inline]
    pub unsafe fn allow_from_tagged<U: Copy, T: Copy>(value: T) -> bool
    where
        CastTraitsSmi: heap_layout::AllowFrom<T, ()>,
        CastTraitsHeapNumber: heap_layout::AllowFrom<T, ()>,
        CastTraitsBigInt: heap_layout::AllowFrom<T, ()>,
        CastTraitsString: heap_layout::AllowFrom<T, ()>,
        CastTraitsSymbol: heap_layout::AllowFrom<T, ()>,
        CastTraitsBoolean: heap_layout::AllowFrom<T, ()>,
        CastTraitsNull: heap_layout::AllowFrom<T, ()>,
        CastTraitsUndefined: heap_layout::AllowFrom<T, ()>,
    {
        is::<U, _, CastTraitsImpl<Smi>, CastTraitsSmi, (), _, CastTraitsSmi, (), _, _, _, _>(value)
            || (is::<U, _, CastTraitsImpl<HeapNumber>, CastTraitsHeapNumber, (), _, CastTraitsHeapNumber, (), _, _, _, _>(
                value,
            ) || (is::<U, _, CastTraitsImpl<BigInt>, CastTraitsBigInt, (), _, CastTraitsBigInt, (), _, _, _, _>(
                value,
            ) || (is::<
                U,
                _,
                CastTraitsImpl<String>,
                CastTraitsString,
                (),
                _,
                CastTraitsString,
                (),
                _,
                _,
                _,
                _,
            >(value)
                || (is::<U, _, CastTraitsImpl<Symbol>, CastTraitsSymbol, (), _, CastTraitsSymbol, (), _, _, _, _>(
                    value,
                ) || (is::<
                    U,
                    _,
                    CastTraitsImpl<Boolean>,
                    CastTraitsBoolean,
                    (),
                    _,
                    CastTraitsBoolean,
                    (),
                    _,
                    _,
                    _,
                    _,
                >(value)
                    || (is::<U, _, CastTraitsImpl<Null>, CastTraitsNull, (), _, CastTraitsNull, (), _, _, _, _>(
                        value,
                    ) || is::<
                        U,
                        _,
                        CastTraitsImpl<Undefined>,
                        CastTraitsUndefined,
                        (),
                        _,
                        CastTraitsUndefined,
                        (),
                        _,
                        _,
                        _,
                        _,
                    >(value)))))))
    }

    #[inline]
    pub unsafe fn allow_from_read_only<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        is_read_only::<Smi, _, CastTraitsSmi, _>(value)
            || (is_read_only::<HeapNumber, _, CastTraitsHeapNumber, _>(value)
                || (is_read_only::<BigInt, _, CastTraitsBigInt, _>(value)
                    || (is_read_only::<String, _, CastTraitsString, _>(value)
                        || (is_read_only::<Symbol, _, CastTraitsSymbol, _>(value)
                            || (is_read_only::<Boolean, _, CastTraitsBoolean, _>(value)
                                || (is_read_only::<Null, _, CastTraitsNull, _>(value)
                                    || is_read_only::<Undefined, _, CastTraitsUndefined, _>(value)))))))
    }

    #[inline]
    pub unsafe fn allow_from_union<T: Copy, U: Copy, V: Copy>(value: TaggedUnion<Union<T, U>, V>) -> bool
    where
        CastTraitsSmi: heap_layout::AllowFrom<V, ()>,
        CastTraitsHeapNumber: heap_layout::AllowFrom<V, ()>,
        CastTraitsBigInt: heap_layout::AllowFrom<V, ()>,
        CastTraitsString: heap_layout::AllowFrom<V, ()>,
        CastTraitsSymbol: heap_layout::AllowFrom<V, ()>,
        CastTraitsBoolean: heap_layout::AllowFrom<V, ()>,
        CastTraitsNull: heap_layout::AllowFrom<V, ()>,
        CastTraitsUndefined: heap_layout::AllowFrom<V, ()>,
    {
        is_union_tagged::<Smi, _, _, CastTraitsSmi, ()>(value)
            || (is_union_tagged::<HeapNumber, _, _, CastTraitsHeapNumber, ()>(value)
                || (is_union_tagged::<BigInt, _, _, CastTraitsBigInt, ()>(value)
                    || (is_union_tagged::<String, _, _, CastTraitsString, ()>(value)
                        || (is_union_tagged::<Symbol, _, _, CastTraitsSymbol, ()>(value)
                            || (is_union_tagged::<Boolean, _, _, CastTraitsBoolean, ()>(value)
                                || (is_union_tagged::<Null, _, _, CastTraitsNull, ()>(value)
                                    || is_union_tagged::<Undefined, _, _, CastTraitsUndefined, ()>(value)))))))
    }

    #[inline]
    pub unsafe fn allow_from<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        CastTraitsHeapNumber: heap_layout::AllowFrom<V, ()>,
        TaggedUnion<Union<W, X>, V>: New<usize>,
        CastTraitsBigInt: heap_layout::AllowFrom<V, ()>,
        CastTraitsString: heap_layout::AllowFrom<V, ()>,
        CastTraitsSymbol: heap_layout::AllowFrom<V, ()>,
        CastTraitsBoolean: heap_layout::AllowFrom<V, ()>,
        CastTraitsNull: heap_layout::AllowFrom<V, ()>,
        CastTraitsUndefined: heap_layout::AllowFrom<V, ()>,
    {
        is_union_smi::<Union<T, U>>(value)
            || (is_union_union::<HeapNumber, Union<T, U>, CastTraitsHeapNumber, V, (), W, X>(value)
                || (is_union_union::<BigInt, Union<T, U>, CastTraitsBigInt, V, (), W, X>(value)
                    || (is_union_union::<String, Union<T, U>, CastTraitsString, V, (), W, X>(value)
                        || (is_union_union::<Symbol, Union<T, U>, CastTraitsSymbol, V, (), W, X>(value)
                            || (is_union_union::<Boolean, Union<T, U>, CastTraitsBoolean, V, (), W, X>(value)
                                || (is_union_union::<Null, Union<T, U>, CastTraitsNull, V, (), W, X>(value)
                                    || is_union_union::<Undefined, Union<T, U>, CastTraitsUndefined, V, (), W, X>(
                                        value,
                                    )))))))
    }

    #[inline]
    pub unsafe fn allow_from_tagged_union<U: Copy, T: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        CastTraitsHeapNumber: heap_layout::AllowFrom<T, ()>,
        T: New<usize>,
        CastTraitsBigInt: heap_layout::AllowFrom<T, ()>,
        CastTraitsString: heap_layout::AllowFrom<T, ()>,
        CastTraitsSymbol: heap_layout::AllowFrom<T, ()>,
        CastTraitsBoolean: heap_layout::AllowFrom<T, ()>,
        CastTraitsNull: heap_layout::AllowFrom<T, ()>,
        CastTraitsUndefined: heap_layout::AllowFrom<T, ()>,
    {
        is_union_smi::<U>(value)
            || (is_union_tagged_2::<HeapNumber, U, CastTraitsHeapNumber, T, ()>(value)
                || (is_union_tagged_2::<BigInt, U, CastTraitsBigInt, T, ()>(value)
                    || (is_union_tagged_2::<String, U, CastTraitsString, T, ()>(value)
                        || (is_union_tagged_2::<Symbol, U, CastTraitsSymbol, T, ()>(value)
                            || (is_union_tagged_2::<Boolean, U, CastTraitsBoolean, T, ()>(value)
                                || (is_union_tagged_2::<Null, U, CastTraitsNull, T, ()>(value)
                                    || is_union_tagged_2::<Undefined, U, CastTraitsUndefined, T, ()>(value)))))))
    }

    #[inline]
    pub unsafe fn allow_from_weak<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
        is_weak_smi(value)
            || (is_weak::<HeapNumber, _, CastTraitsHeapNumber, _>(value)
                || (is_weak::<BigInt, _, CastTraitsBigInt, _>(value)
                    || (is_weak::<String, _, CastTraitsString, _>(value)
                        || (is_weak::<Symbol, _, CastTraitsSymbol, _>(value)
                            || (is_weak::<Boolean, _, CastTraitsBoolean, _>(value)
                                || (is_weak::<Null, _, CastTraitsNull, _>(value)
                                    || is_weak::<Undefined, _, CastTraitsUndefined, _>(value)))))))
    }
}

impl CastTraitsImplUnion<MaybeObject> {
    #[inline]
    pub unsafe fn allow_from_tagged_2<U: Copy>(value: Tagged<U>) -> bool {
        is_2::<Smi, _, _, CastTraitsSmi, _>(value)
            || (is_2::<HeapObject, _, _, CastTraitsHeapObject, _>(value)
                || is::<U, _, CastTraitsImplWeak<Weak<HeapObject>>, (), (), false, _, _, _, _, _, _>(value))
    }

    #[inline]
    pub unsafe fn allow_from_tagged<U: Copy, T: Copy>(value: T) -> bool
    where
        CastTraitsSmi: heap_layout::AllowFrom<T, ()>,
        CastTraitsHeapObject: heap_layout::AllowFrom<T, ()>,
    {
        is::<U, _, CastTraitsImpl<Smi>, CastTraitsSmi, (), _, CastTraitsSmi, (), _, _, _, _>(value)
            || (is::<U, _, CastTraitsImpl<HeapObject>, CastTraitsHeapObject, (), _, CastTraitsHeapObject, (), _, _, _, _>(
                value,
            ) || is::<U, _, CastTraitsImplWeak<Weak<HeapObject>>, (), (), false, _, _, _, _, _, _>(value))
    }

    #[inline]
    pub unsafe fn allow_from_read_only<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        is_read_only::<Smi, _, CastTraitsSmi, _>(value)
            || (is_read_only::<HeapObject, _, CastTraitsHeapObject, _>(value)
                || is::<ReadOnly<T>, _, CastTraitsImplWeak<Weak<HeapObject>>, (), (), false, _, _, _, _, _, _>(value))
    }

    #[inline]
    pub unsafe fn allow_from_union<T: Copy, U: Copy, V: Copy>(value: TaggedUnion<Union<T, U>, V>) -> bool
    where
        CastTraitsSmi: heap_layout::AllowFrom<V, ()>,
        CastTraitsHeapObject: heap_layout::AllowFrom<V, ()>,
    {
        is_union_tagged::<Smi, _, _, CastTraitsSmi, ()>(value)
            || (is_union_tagged::<HeapObject, _, _, CastTraitsHeapObject, ()>(value)
                || is::<Union<T, U>, _, CastTraitsImplWeak<Weak<HeapObject>>, (), (), false, _, _, _, _, _, _>(value))
    }

    #[inline]
    pub unsafe fn allow_from<T: Copy, U: Copy, V: Copy>(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        is_union_smi::<Union<T, U>>(value)
            || (is_union_union::<HeapObject, Union<T, U>, CastTraitsHeapObject, TaggedHeapObject, _, V, ByteArray>(
                value,
            ) || is_union_weak_union::<T, U, HeapObject, CastTraitsHeapObject>(value))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_tagged_union<U: Copy, T: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        CastTraitsHeapObject: heap_layout::AllowFrom<T, ()>,
        T: New<usize>,
    {
        is_union_smi::<U>(value)
            || (is_union_tagged_2::<HeapObject, U, CastTraitsHeapObject, T, ()>(value)
                || is_union_weak_tagged::<U, HeapObject, CastTraitsHeapObject>(value))
    }

    #[inline]
    pub unsafe fn allow_from_weak<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
        is_weak_smi(value)
            || (is_weak::<HeapObject, _, CastTraitsHeapObject, _>(value)
                || is_weak_weak::<_, HeapObject, CastTraitsHeapObject>(value))
    }
}

impl CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>> {
    #[inline]
    pub unsafe fn allow_from_union_5<T: Copy, U: Copy>(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        is_union_smi::<Union<T, U>>(value) || is_union_weak_union::<T, U, FixedArray, CastTraitsFixedArray>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_tagged_union_3<U: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        is_union_smi::<U>(value) || is_union_weak_tagged::<U, FixedArray, CastTraitsFixedArray>(value)
    }

    #[inline]
    pub unsafe fn allow_from_weak_3<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
        is_weak_smi(value) || is_weak_weak::<_, FixedArray, CastTraitsFixedArray>(value)
    }
}

impl CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>> {
    #[inline]
    pub unsafe fn allow_from_tagged_2<U: Copy>(value: Tagged<U>) -> bool {
        is::<U, _, CastTraitsImplWeak<Weak<FixedArray>>, (), (), false, _, _, _, _, _, _>(value)
            || is_2::<ByteArray, _, _, CastTraitsByteArray, _>(value)
    }

    #[inline]
    pub unsafe fn allow_from_read_only_2<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        is::<ReadOnly<T>, _, CastTraitsImplWeak<Weak<FixedArray>>, (), (), false, _, _, _, _, _, _>(value)
            || is_read_only::<ByteArray, _, CastTraitsByteArray, _>(value)
    }

    #[inline]
    pub unsafe fn allow_from_union_4<T: Copy, U: Copy, V: Copy>(value: TaggedUnion<Union<T, U>, V>) -> bool
    where
        CastTraitsByteArray: heap_layout::AllowFrom<V, ()>,
    {
        is::<Union<T, U>, _, CastTraitsImplWeak<Weak<FixedArray>>, (), (), false, _, _, _, _, _, _>(value)
            || is_union_tagged::<ByteArray, _, _, CastTraitsByteArray, ()>(value)
    }

    #[inline]
    pub unsafe fn allow_from_union<T: Copy, U: Copy, V: Copy>(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        is_union_weak_union::<T, U, FixedArray, CastTraitsFixedArray>(value)
            || is_union_union::<ByteArray, Union<T, U>, CastTraitsByteArray, TaggedHeapObject, _, V, ByteArray>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_tagged_union<U: Copy, T: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        CastTraitsByteArray: heap_layout::AllowFrom<T, ()>,
        T: New<usize>,
    {
        is_union_weak_tagged::<U, FixedArray, CastTraitsFixedArray>(value)
            || is_union_tagged_2::<ByteArray, U, CastTraitsByteArray, T, ()>(value)
    }

    #[inline]
    pub unsafe fn allow_from_weak<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
        is_weak_weak::<_, FixedArray, CastTraitsFixedArray>(value)
            || is_weak::<ByteArray, _, CastTraitsByteArray, _>(value)
    }
}

impl CastTraitsImplUnionFixedArrayWeak {
    #[inline]
    pub unsafe fn allow_from_union<T: Copy, U: Copy>(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        is_union_weak_union::<T, U, FixedArray, CastTraitsFixedArray>(value)
            || is_union_weak_union::<T, U, ByteArray, CastTraitsByteArray>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_tagged_union<U: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        is_union_weak_tagged::<U, FixedArray, CastTraitsFixedArray>(value)
            || is_union_weak_tagged::<U, ByteArray, CastTraitsByteArray>(value)
    }

    #[inline]
    pub unsafe fn allow_from_weak<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
        is_weak_weak::<_, FixedArray, CastTraitsFixedArray>(value)
            || is_weak_weak::<_, ByteArray, CastTraitsByteArray>(value)
    }
}

rt::forward!(CastTraitsImplUnionBytecodeArray as AllowFrom<TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>, Union<Smi, TrustedObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>) -> bool = Self::allow_from);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    AllowFrom<TaggedObject, Object, V, W, false, X, Y, Z, T2> for CastTraitsImplUnion<Union<T, U>>
where
    V: AllowFrom<TaggedObject, Object, W, X, false, (), (), (), ()>,
    Y: AllowFrom<TaggedObject, Object, Z, T2, false, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool {
        CastTraitsImplUnion::<Union<T, U>>::allow_from::<Object, TaggedObject, V, W, X, false, Y, Z, T2>(value)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    AllowFrom<TaggedHeapObject, HeapObject, V, W, false, X, Y, Z, T2> for CastTraitsImplUnion<Union<T, U>>
where
    V: AllowFrom<TaggedHeapObject, HeapObject, W, X, false, (), (), (), ()>,
    Y: AllowFrom<TaggedHeapObject, HeapObject, Z, T2, false, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool {
        CastTraitsImplUnion::<Union<T, U>>::allow_from::<HeapObject, TaggedHeapObject, V, W, X, false, Y, Z, T2>(value)
    }
}

impl<T: Copy> AllowFrom<Tagged<T>, T, (), (), false, (), (), (), ()> for CastTraitsImplUnionFixedArrayWeak {
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<T>) -> bool {
        CastTraitsImplUnionFixedArrayWeak::allow_from::<
            T,
            Tagged<T>,
            CastTraitsImplWeak<Weak<FixedArray>>,
            (),
            (),
            false,
            CastTraitsImplWeak<Weak<ByteArray>>,
            (),
            (),
        >(value)
    }
}

rt::forward!(CastTraitsImplUnionFixedArrayWeak as AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>: allow_from(value: TaggedClearedWeakValue) -> bool = Self::allow_from::<ClearedWeakValue, TaggedClearedWeakValue, CastTraitsImplWeak<Weak<FixedArray>>, (), (), true, CastTraitsImplWeak<Weak<ByteArray>>, (), ()>);

impl<T: Copy, U: Copy> AllowFrom<TaggedReadOnly<ReadOnly<T>, U>, ReadOnly<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnionFixedArrayWeak
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedReadOnly<ReadOnly<T>, U>) -> bool {
        CastTraitsImplUnionFixedArrayWeak::allow_from::<
            ReadOnly<T>,
            TaggedReadOnly<ReadOnly<T>, U>,
            CastTraitsImplWeak<Weak<FixedArray>>,
            (),
            (),
            false,
            CastTraitsImplWeak<Weak<ByteArray>>,
            (),
            (),
        >(value)
    }
}

rt::forward!(CastTraitsImplUnionFixedArrayWeak as AllowFrom<TaggedSmi, Smi, (), (), false, (), (), (), ()>: allow_from(value: TaggedSmi) -> bool = Self::allow_from::<Smi, TaggedSmi, CastTraitsImplWeak<Weak<FixedArray>>, (), (), false, CastTraitsImplWeak<Weak<ByteArray>>, (), ()>);

impl<T: Copy> AllowFrom<TaggedUnion<Union<T, ByteArray>>, Union<T, ByteArray>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnionFixedArrayWeak
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
        CastTraitsImplUnionFixedArrayWeak::allow_from::<
            Union<T, ByteArray>,
            TaggedUnion<Union<T, ByteArray>>,
            CastTraitsImplWeak<Weak<FixedArray>>,
            (),
            (),
            false,
            CastTraitsImplWeak<Weak<ByteArray>>,
            (),
            (),
        >(value)
    }
}

rt::forward!(CastTraitsImplUnionFixedArrayWeak as AllowFrom<TaggedUnion<Union<Smi, FixedArray>, TaggedObject>, Union<Smi, FixedArray>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<Union<Smi, FixedArray>, TaggedObject>) -> bool = Self::allow_from::<Union<Smi, FixedArray>, TaggedUnion<Union<Smi, FixedArray>, TaggedObject>, CastTraitsImplWeak<Weak<FixedArray>>, (), (), false, CastTraitsImplWeak<Weak<ByteArray>>, (), ()>);
rt::forward!(CastTraitsImplUnion<Union<Code, BytecodeArray>> as AllowFrom<TaggedUnion<Union3<Code, BytecodeArray, Undefined>>, Union3<Code, BytecodeArray, Undefined>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<Union3<Code, BytecodeArray, Undefined>>) -> bool = Self::allow_from_union_2::<Union3<Code, BytecodeArray, Undefined>, TaggedHeapObject, CastTraitsCode, (), CastTraitsBytecodeArray, ()>);

impl<T: Copy> AllowFrom<TaggedUnion<Union<T, ByteArray>>, Union<T, ByteArray>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<FixedArray, ByteArray>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, ByteArray>>::allow_from_union_2::<
            Union<T, ByteArray>,
            TaggedHeapObject,
            CastTraitsFixedArray,
            (),
            CastTraitsByteArray,
            (),
        >(value)
    }
}

rt::forward!(CastTraitsImplUnion<Union<FixedArray, ByteArray>> as AllowFrom<TaggedUnion<Union<Smi, FixedArray>, TaggedObject>, Union<Smi, FixedArray>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<Union<Smi, FixedArray>, TaggedObject>) -> bool = Self::allow_from_union_2::<Union<Smi, FixedArray>, TaggedObject, CastTraitsFixedArray, (), CastTraitsByteArray, ()>);

impl<T: Copy> AllowFrom<TaggedUnion<Union<T, ByteArray>>, Union<T, ByteArray>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<ReadOnly<FixedArray>, ByteArray>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
        CastTraitsImplUnion::<Union<ReadOnly<FixedArray>, ByteArray>>::allow_from_union_2::<
            Union<T, ByteArray>,
            TaggedHeapObject,
            CastTraitsReadOnly<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            CastTraitsByteArray,
            (),
        >(value)
    }
}

rt::forward!(CastTraitsImplUnion<Union<ReadOnly<FixedArray>, ByteArray>> as AllowFrom<TaggedUnion<Union<Smi, FixedArray>, TaggedObject>, Union<Smi, FixedArray>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<Union<Smi, FixedArray>, TaggedObject>) -> bool = Self::allow_from_union_2::<Union<Smi, FixedArray>, TaggedObject, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, CastTraitsByteArray, ()>);

impl<T: Copy> AllowFrom<TaggedUnion<Union<T, ByteArray>>, Union<T, ByteArray>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<Smi, FixedArray>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
        CastTraitsImplUnion::<Union<Smi, FixedArray>>::allow_from_union_2::<
            Union<T, ByteArray>,
            TaggedHeapObject,
            CastTraitsSmi,
            (),
            CastTraitsFixedArray,
            (),
        >(value)
    }
}

rt::forward!(CastTraitsImplUnion<Union<Smi, FixedArray>> as AllowFrom<TaggedUnion<Union<Smi, FixedArray>, TaggedObject>, Union<Smi, FixedArray>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<Union<Smi, FixedArray>, TaggedObject>) -> bool = Self::allow_from_union_2::<Union<Smi, FixedArray>, TaggedObject, CastTraitsSmi, (), CastTraitsFixedArray, ()>);

impl<T: Copy> AllowFrom<TaggedUnion<Union<T, ByteArray>>, Union<T, ByteArray>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Number>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
        CastTraitsImplUnion::<Number>::allow_from_union_2::<
            Union<T, ByteArray>,
            TaggedHeapObject,
            CastTraitsSmi,
            (),
            CastTraitsHeapNumber,
            (),
        >(value)
    }
}

rt::forward!(CastTraitsImplUnion<Number> as AllowFrom<TaggedUnion<Union<Smi, FixedArray>, TaggedObject>, Union<Smi, FixedArray>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<Union<Smi, FixedArray>, TaggedObject>) -> bool = Self::allow_from_union_2::<Union<Smi, FixedArray>, TaggedObject, CastTraitsSmi, (), CastTraitsHeapNumber, ()>);

impl<T: Copy> AllowFrom<TaggedUnion<Union<T, ByteArray>>, Union<T, ByteArray>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<Smi, ReadOnly<FixedArray>>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
        CastTraitsImplUnion::<Union<Smi, ReadOnly<FixedArray>>>::allow_from_union_2::<
            Union<T, ByteArray>,
            TaggedHeapObject,
            CastTraitsSmi,
            (),
            CastTraitsReadOnly<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

rt::forward!(CastTraitsImplUnion<Union<Smi, ReadOnly<FixedArray>>> as AllowFrom<TaggedUnion<Union<Smi, FixedArray>, TaggedObject>, Union<Smi, FixedArray>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<Union<Smi, FixedArray>, TaggedObject>) -> bool = Self::allow_from_union_2::<Union<Smi, FixedArray>, TaggedObject, CastTraitsSmi, (), CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);

impl<T: Copy> AllowFrom<Tagged<T>, T, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<FixedArray, ByteArray>>
{
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<T>) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, ByteArray>>::allow_from_tagged::<
            T,
            CastTraitsFixedArray,
            (),
            CastTraitsByteArray,
            (),
        >(value)
    }
}

impl<T: Copy> AllowFrom<Tagged<T>, T, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<ReadOnly<FixedArray>, ByteArray>>
{
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<T>) -> bool {
        CastTraitsImplUnion::<Union<ReadOnly<FixedArray>, ByteArray>>::allow_from_tagged::<
            T,
            CastTraitsReadOnly<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            CastTraitsByteArray,
            (),
        >(value)
    }
}

impl<T: Copy> AllowFrom<Tagged<T>, T, (), (), false, (), (), (), ()> for CastTraitsImplUnion<Union<Smi, FixedArray>> {
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<T>) -> bool {
        CastTraitsImplUnion::<Union<Smi, FixedArray>>::allow_from_tagged::<T, CastTraitsSmi, (), CastTraitsFixedArray, ()>(
            value,
        )
    }
}

impl<T: Copy> AllowFrom<Tagged<T>, T, (), (), false, (), (), (), ()> for CastTraitsImplUnion<Number> {
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<T>) -> bool {
        CastTraitsImplUnion::<Number>::allow_from_tagged::<T, CastTraitsSmi, (), CastTraitsHeapNumber, ()>(value)
    }
}

impl<T: Copy> AllowFrom<Tagged<T>, T, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<Smi, ReadOnly<FixedArray>>>
{
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<T>) -> bool {
        CastTraitsImplUnion::<Union<Smi, ReadOnly<FixedArray>>>::allow_from_tagged::<
            T,
            CastTraitsSmi,
            (),
            CastTraitsReadOnly<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

rt::forward!(CastTraitsImplUnion<Union<FixedArray, ByteArray>> as AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>: allow_from(value: TaggedClearedWeakValue) -> bool = Self::allow_from_cleared_weak_value);
rt::forward!(CastTraitsImplUnion<Union<ReadOnly<FixedArray>, ByteArray>> as AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>: allow_from(value: TaggedClearedWeakValue) -> bool = Self::allow_from_cleared_weak_value);
rt::forward!(CastTraitsImplUnion<Union<Smi, FixedArray>> as AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>: allow_from(value: TaggedClearedWeakValue) -> bool = Self::allow_from_cleared_weak_value);
rt::forward!(CastTraitsImplUnion<Number> as AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>: allow_from(value: TaggedClearedWeakValue) -> bool = Self::allow_from_cleared_weak_value);
rt::forward!(CastTraitsImplUnion<Union<Smi, ReadOnly<FixedArray>>> as AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>: allow_from(value: TaggedClearedWeakValue) -> bool = Self::allow_from_cleared_weak_value);

impl<T: Copy> AllowFrom<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<FixedArray, ByteArray>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, ByteArray>>::allow_from_read_only::<
            T,
            CastTraitsFixedArray,
            (),
            CastTraitsByteArray,
            (),
        >(value)
    }
}

impl<T: Copy> AllowFrom<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<ReadOnly<FixedArray>, ByteArray>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        CastTraitsImplUnion::<Union<ReadOnly<FixedArray>, ByteArray>>::allow_from_read_only::<
            T,
            CastTraitsReadOnly<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            CastTraitsByteArray,
            (),
        >(value)
    }
}

impl<T: Copy> AllowFrom<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<Smi, FixedArray>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        CastTraitsImplUnion::<Union<Smi, FixedArray>>::allow_from_read_only::<
            T,
            CastTraitsSmi,
            (),
            CastTraitsFixedArray,
            (),
        >(value)
    }
}

impl<T: Copy> AllowFrom<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Number>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        CastTraitsImplUnion::<Number>::allow_from_read_only::<T, CastTraitsSmi, (), CastTraitsHeapNumber, ()>(value)
    }
}

impl<T: Copy> AllowFrom<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<Smi, ReadOnly<FixedArray>>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        CastTraitsImplUnion::<Union<Smi, ReadOnly<FixedArray>>>::allow_from_read_only::<
            T,
            CastTraitsSmi,
            (),
            CastTraitsReadOnly<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

rt::forward!(CastTraitsImplUnion<Union<FixedArray, ByteArray>> as AllowFrom<TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>, ReadOnly<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>) -> bool = Self::allow_from_heap_object_read_only::<CastTraitsFixedArray, (), CastTraitsByteArray, ()>);
rt::forward!(CastTraitsImplUnion<Union<ReadOnly<FixedArray>, ByteArray>> as AllowFrom<TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>, ReadOnly<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>) -> bool = Self::allow_from_heap_object_read_only::<CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, CastTraitsByteArray, ()>);
rt::forward!(CastTraitsImplUnion<Union<Smi, FixedArray>> as AllowFrom<TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>, ReadOnly<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>) -> bool = Self::allow_from_heap_object_read_only::<CastTraitsSmi, (), CastTraitsFixedArray, ()>);
rt::forward!(CastTraitsImplUnion<Number> as AllowFrom<TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>, ReadOnly<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>) -> bool = Self::allow_from_heap_object_read_only::<CastTraitsSmi, (), CastTraitsHeapNumber, ()>);
rt::forward!(CastTraitsImplUnion<Union<Smi, ReadOnly<FixedArray>>> as AllowFrom<TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>, ReadOnly<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>) -> bool = Self::allow_from_heap_object_read_only::<CastTraitsSmi, (), CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(CastTraitsImplUnion<Union<FixedArray, ByteArray>> as AllowFrom<TaggedSmi, Smi, (), (), false, (), (), (), ()>: allow_from(value: TaggedSmi) -> bool = Self::allow_from_smi_tagged::<CastTraitsFixedArray, (), CastTraitsByteArray, ()>);
rt::forward!(CastTraitsImplUnion<Union<ReadOnly<FixedArray>, ByteArray>> as AllowFrom<TaggedSmi, Smi, (), (), false, (), (), (), ()>: allow_from(value: TaggedSmi) -> bool = Self::allow_from_smi_tagged::<CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, CastTraitsByteArray, ()>);
rt::forward!(CastTraitsImplUnion<Union<Smi, FixedArray>> as AllowFrom<TaggedSmi, Smi, (), (), false, (), (), (), ()>: allow_from(value: TaggedSmi) -> bool = Self::allow_from_smi_tagged::<CastTraitsSmi, (), CastTraitsFixedArray, ()>);
rt::forward!(CastTraitsImplUnion<Number> as AllowFrom<TaggedSmi, Smi, (), (), false, (), (), (), ()>: allow_from(value: TaggedSmi) -> bool = Self::allow_from_smi_tagged::<CastTraitsSmi, (), CastTraitsHeapNumber, ()>);
rt::forward!(CastTraitsImplUnion<Union<Smi, ReadOnly<FixedArray>>> as AllowFrom<TaggedSmi, Smi, (), (), false, (), (), (), ()>: allow_from(value: TaggedSmi) -> bool = Self::allow_from_smi_tagged::<CastTraitsSmi, (), CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(CastTraitsImplUnion<Union<FixedArray, ByteArray>> as AllowFrom<TaggedUnionByteArrayWeakUnion, Union<FixedArray, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakUnion) -> bool = Self::allow_from_union_3::<FixedArray, Weak<ByteArray>, CastTraitsFixedArray, TaggedHeapObject, (), FixedArray, ByteArray>);
rt::forward!(CastTraitsImplUnion<Union<FixedArray, ByteArray>> as AllowFrom<TaggedUnionByteArrayWeakReadOnly, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakReadOnly) -> bool = Self::allow_from_union_3::<ReadOnly<FixedArray>, Weak<ByteArray>, CastTraitsFixedArray, TaggedHeapObject, (), ReadOnly<FixedArray>, ByteArray>);
rt::forward!(CastTraitsImplUnion<Union<FixedArray, ByteArray>> as AllowFrom<TaggedUnionFixedArrayWeakSmi, Union<Smi, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakSmi) -> bool = Self::allow_from_union_3::<Smi, Weak<FixedArray>, CastTraitsFixedArray, TaggedObject, (), Smi, FixedArray>);

impl<T: Copy>
    AllowFrom<
        TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        Union<Weak<FixedArray>, T>,
        (),
        (),
        false,
        (),
        (),
        (),
        (),
    > for CastTraitsImplUnion<Union<FixedArray, ByteArray>>
{
    #[inline(always)]
    unsafe fn allow_from(
        value: TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, ByteArray>>::allow_from_union_3::<
            Weak<FixedArray>,
            T,
            CastTraitsFixedArray,
            TaggedHeapObject,
            (),
            FixedArray,
            ByteArray,
        >(value)
    }
}

rt::forward!(CastTraitsImplUnion<Union<ReadOnly<FixedArray>, ByteArray>> as AllowFrom<TaggedUnionByteArrayWeakUnion, Union<FixedArray, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakUnion) -> bool = Self::allow_from_union_3::<FixedArray, Weak<ByteArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedHeapObject, CastTraitsFixedArray, FixedArray, ByteArray>);
rt::forward!(CastTraitsImplUnion<Union<ReadOnly<FixedArray>, ByteArray>> as AllowFrom<TaggedUnionByteArrayWeakReadOnly, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakReadOnly) -> bool = Self::allow_from_union_3::<ReadOnly<FixedArray>, Weak<ByteArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedHeapObject, CastTraitsFixedArray, ReadOnly<FixedArray>, ByteArray>);
rt::forward!(CastTraitsImplUnion<Union<ReadOnly<FixedArray>, ByteArray>> as AllowFrom<TaggedUnionFixedArrayWeakSmi, Union<Smi, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakSmi) -> bool = Self::allow_from_union_3::<Smi, Weak<FixedArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedObject, CastTraitsFixedArray, Smi, FixedArray>);

impl<T: Copy>
    AllowFrom<
        TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        Union<Weak<FixedArray>, T>,
        (),
        (),
        false,
        (),
        (),
        (),
        (),
    > for CastTraitsImplUnion<Union<ReadOnly<FixedArray>, ByteArray>>
{
    #[inline(always)]
    unsafe fn allow_from(
        value: TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        CastTraitsImplUnion::<Union<ReadOnly<FixedArray>, ByteArray>>::allow_from_union_3::<
            Weak<FixedArray>,
            T,
            CastTraitsReadOnly<ReadOnly<FixedArray>>,
            TaggedHeapObject,
            CastTraitsFixedArray,
            FixedArray,
            ByteArray,
        >(value)
    }
}

rt::forward!(CastTraitsImplUnion<Union<FixedArray, ByteArray>> as AllowFrom<TaggedUnionFixedArrayWeakFixedArray, Union<FixedArray, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakFixedArray) -> bool = Self::allow_from_fixed_array_union_2::<CastTraitsFixedArray, ()>);
rt::forward!(CastTraitsImplUnion<Union<ReadOnly<FixedArray>, ByteArray>> as AllowFrom<TaggedUnionFixedArrayWeakFixedArray, Union<FixedArray, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakFixedArray) -> bool = Self::allow_from_fixed_array_union_2::<CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(CastTraitsImplUnion<Union<FixedArray, ByteArray>> as AllowFrom<TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, HeapObjectReference, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union_2::<HeapObjectReference, CastTraitsFixedArray, TaggedHeapObject, ()>);
rt::forward!(CastTraitsImplUnion<Union<FixedArray, ByteArray>> as AllowFrom<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, MaybeObject, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union_2::<MaybeObject, CastTraitsFixedArray, TaggedObject, ()>);
rt::forward!(CastTraitsImplUnion<Union<ReadOnly<FixedArray>, ByteArray>> as AllowFrom<TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, HeapObjectReference, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union_2::<HeapObjectReference, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedHeapObject, CastTraitsFixedArray>);
rt::forward!(CastTraitsImplUnion<Union<ReadOnly<FixedArray>, ByteArray>> as AllowFrom<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, MaybeObject, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union_2::<MaybeObject, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedObject, CastTraitsFixedArray>);

impl<T: Copy> AllowFrom<TaggedWeak<Weak<T>>, Weak<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<FixedArray, ByteArray>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedWeak<Weak<T>>) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, ByteArray>>::allow_from_weak_2::<T, CastTraitsFixedArray, ()>(value)
    }
}

impl<T: Copy> AllowFrom<TaggedWeak<Weak<T>>, Weak<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<ReadOnly<FixedArray>, ByteArray>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedWeak<Weak<T>>) -> bool {
        CastTraitsImplUnion::<Union<ReadOnly<FixedArray>, ByteArray>>::allow_from_weak_2::<
            T,
            CastTraitsReadOnly<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

rt::forward!(CastTraitsImplUnion<Union<FixedArray, ByteArray>> as AllowFrom<TaggedHeapObjectWeak, Weak<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedHeapObjectWeak) -> bool = Self::allow_from_heap_object_weak_2::<CastTraitsFixedArray, ()>);
rt::forward!(CastTraitsImplUnion<Union<ReadOnly<FixedArray>, ByteArray>> as AllowFrom<TaggedHeapObjectWeak, Weak<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedHeapObjectWeak) -> bool = Self::allow_from_heap_object_weak_2::<CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);

impl<T: Copy, U: Copy> AllowFrom<Tagged<T>, T, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<FixedArray, Weak<U>>>
{
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<T>) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, Weak<U>>>::allow_from_tagged_2::<T, CastTraitsFixedArray, ()>(value)
    }
}

impl<T: Copy> AllowFrom<Tagged<T>, T, (), (), false, (), (), (), ()> for CastTraitsImplUnionFixedArrayReadOnly {
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<T>) -> bool {
        CastTraitsImplUnionFixedArrayReadOnly::allow_from_tagged_2::<
            T,
            CastTraitsReadOnly<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

impl<T: Copy> AllowFrom<Tagged<T>, T, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>>
{
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<T>) -> bool {
        CastTraitsImplUnion::<Union<Smi, Weak<FixedArray>>>::allow_from_tagged_2::<T, CastTraitsSmi, ()>(value)
    }
}

impl<T: Copy> AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<FixedArray, Weak<T>>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedClearedWeakValue) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, Weak<T>>>::allow_from_cleared_weak_value_2(value)
    }
}

rt::forward!(CastTraitsImplUnionFixedArrayReadOnly as AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>: allow_from(value: TaggedClearedWeakValue) -> bool = Self::allow_from_cleared_weak_value_2);
rt::forward!(CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>> as AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>: allow_from(value: TaggedClearedWeakValue) -> bool = Self::allow_from_cleared_weak_value_2);

impl<T: Copy, U: Copy> AllowFrom<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<FixedArray, Weak<U>>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, Weak<U>>>::allow_from_read_only_2::<T, CastTraitsFixedArray, ()>(value)
    }
}

impl<T: Copy> AllowFrom<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnionFixedArrayReadOnly
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        CastTraitsImplUnionFixedArrayReadOnly::allow_from_read_only_2::<
            T,
            CastTraitsReadOnly<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

impl<T: Copy> AllowFrom<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        CastTraitsImplUnion::<Union<Smi, Weak<FixedArray>>>::allow_from_read_only_2::<T, CastTraitsSmi, ()>(value)
    }
}

impl<T: Copy>
    AllowFrom<
        TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
        ReadOnly<HeapObject>,
        (),
        (),
        false,
        (),
        (),
        (),
        (),
    > for CastTraitsImplUnion<Union<FixedArray, Weak<T>>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, Weak<T>>>::allow_from_heap_object_read_only_2::<CastTraitsFixedArray, ()>(
            value,
        )
    }
}

rt::forward!(CastTraitsImplUnionFixedArrayReadOnly as AllowFrom<TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>, ReadOnly<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>) -> bool = Self::allow_from_heap_object_read_only_2::<CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>> as AllowFrom<TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>, ReadOnly<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>) -> bool = Self::allow_from_heap_object_read_only_2::<CastTraitsSmi, ()>);

impl<T: Copy> AllowFrom<TaggedSmi, Smi, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<FixedArray, Weak<T>>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedSmi) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, Weak<T>>>::allow_from_smi_tagged_2::<CastTraitsFixedArray, ()>(value)
    }
}

rt::forward!(CastTraitsImplUnionFixedArrayReadOnly as AllowFrom<TaggedSmi, Smi, (), (), false, (), (), (), ()>: allow_from(value: TaggedSmi) -> bool = Self::allow_from_smi_tagged_2::<CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>> as AllowFrom<TaggedSmi, Smi, (), (), false, (), (), (), ()>: allow_from(value: TaggedSmi) -> bool = Self::allow_from_smi_tagged_2::<CastTraitsSmi, ()>);

impl<T: Copy, U: Copy> AllowFrom<TaggedUnion<Union<T, ByteArray>>, Union<T, ByteArray>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<FixedArray, Weak<U>>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, Weak<U>>>::allow_from_union_3::<
            T,
            ByteArray,
            TaggedHeapObject,
            CastTraitsFixedArray,
            (),
        >(value)
    }
}

impl<T: Copy>
    AllowFrom<TaggedUnion<Union<Smi, FixedArray>, TaggedObject>, Union<Smi, FixedArray>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<FixedArray, Weak<T>>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnion<Union<Smi, FixedArray>, TaggedObject>) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, Weak<T>>>::allow_from_union_3::<
            Smi,
            FixedArray,
            TaggedObject,
            CastTraitsFixedArray,
            (),
        >(value)
    }
}

impl<T: Copy> AllowFrom<TaggedUnion<Union<T, ByteArray>>, Union<T, ByteArray>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnionFixedArrayReadOnly
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
        CastTraitsImplUnionFixedArrayReadOnly::allow_from_union_3::<
            T,
            ByteArray,
            TaggedHeapObject,
            CastTraitsReadOnly<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

rt::forward!(CastTraitsImplUnionFixedArrayReadOnly as AllowFrom<TaggedUnion<Union<Smi, FixedArray>, TaggedObject>, Union<Smi, FixedArray>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<Union<Smi, FixedArray>, TaggedObject>) -> bool = Self::allow_from_union_3::<Smi, FixedArray, TaggedObject, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);

impl<T: Copy> AllowFrom<TaggedUnion<Union<T, ByteArray>>, Union<T, ByteArray>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
        CastTraitsImplUnion::<Union<Smi, Weak<FixedArray>>>::allow_from_union_3::<
            T,
            ByteArray,
            TaggedHeapObject,
            CastTraitsSmi,
            (),
        >(value)
    }
}

rt::forward!(CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>> as AllowFrom<TaggedUnion<Union<Smi, FixedArray>, TaggedObject>, Union<Smi, FixedArray>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<Union<Smi, FixedArray>, TaggedObject>) -> bool = Self::allow_from_union_3::<Smi, FixedArray, TaggedObject, CastTraitsSmi, ()>);

impl<T: Copy, U: Copy>
    AllowFrom<TaggedUnionByteArrayWeakUnion, Union<FixedArray, Weak<ByteArray>>, U, (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<FixedArray, Weak<T>>>
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnionByteArrayWeakUnion) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, Weak<T>>>::allow_from_union_4::<
            FixedArray,
            Weak<ByteArray>,
            CastTraitsFixedArray,
            (),
            FixedArray,
            U,
        >(value)
    }
}

impl<T: Copy, U: Copy>
    AllowFrom<
        TaggedUnionByteArrayWeakReadOnly,
        Union<ReadOnly<FixedArray>, Weak<ByteArray>>,
        U,
        (),
        false,
        (),
        (),
        (),
        (),
    > for CastTraitsImplUnion<Union<FixedArray, Weak<T>>>
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnionByteArrayWeakReadOnly) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, Weak<T>>>::allow_from_union_4::<
            ReadOnly<FixedArray>,
            Weak<ByteArray>,
            CastTraitsFixedArray,
            (),
            ReadOnly<FixedArray>,
            U,
        >(value)
    }
}

impl<T: Copy, U: Copy> AllowFrom<TaggedUnionByteArray, Union<Weak<FixedArray>, ByteArray>, U, (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<FixedArray, Weak<T>>>
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnionByteArray) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, Weak<T>>>::allow_from_union_4::<
            Weak<FixedArray>,
            ByteArray,
            CastTraitsFixedArray,
            (),
            FixedArray,
            U,
        >(value)
    }
}

rt::forward!(CastTraitsImplUnionFixedArrayReadOnly as AllowFrom<TaggedUnionByteArrayWeakUnion, Union<FixedArray, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakUnion) -> bool = Self::allow_from_union_4::<FixedArray, Weak<ByteArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, FixedArray, CastTraitsByteArray>);
rt::forward!(CastTraitsImplUnionFixedArrayReadOnly as AllowFrom<TaggedUnionByteArrayWeakReadOnly, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakReadOnly) -> bool = Self::allow_from_union_4::<ReadOnly<FixedArray>, Weak<ByteArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, ReadOnly<FixedArray>, CastTraitsByteArray>);
rt::forward!(CastTraitsImplUnionFixedArrayReadOnly as AllowFrom<TaggedUnionByteArray, Union<Weak<FixedArray>, ByteArray>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArray) -> bool = Self::allow_from_union_4::<Weak<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, FixedArray, CastTraitsByteArray>);

impl<T: Copy, U: Copy>
    AllowFrom<TaggedUnionFixedArrayWeakFixedArray, Union<FixedArray, Weak<FixedArray>>, U, (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<FixedArray, Weak<T>>>
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnionFixedArrayWeakFixedArray) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, Weak<T>>>::allow_from_fixed_array_union_2::<CastTraitsFixedArray, (), U>(
            value,
        )
    }
}

rt::forward!(CastTraitsImplUnionFixedArrayReadOnly as AllowFrom<TaggedUnionFixedArrayWeakFixedArray, Union<FixedArray, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakFixedArray) -> bool = Self::allow_from_fixed_array_union_2::<CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, CastTraitsByteArray>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    AllowFrom<
        TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        HeapObjectReference,
        U,
        (),
        false,
        (),
        (),
        (),
        (),
    > for CastTraitsImplUnion<Union<FixedArray, Weak<T>>>
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn allow_from(
        value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, Weak<T>>>::allow_from_tagged_union_2::<
            HeapObjectReference,
            CastTraitsFixedArray,
            TaggedHeapObject,
            (),
            U,
        >(value)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    AllowFrom<
        TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        MaybeObject,
        U,
        (),
        false,
        (),
        (),
        (),
        (),
    > for CastTraitsImplUnion<Union<FixedArray, Weak<T>>>
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn allow_from(
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, Weak<T>>>::allow_from_tagged_union_2::<
            MaybeObject,
            CastTraitsFixedArray,
            TaggedObject,
            (),
            U,
        >(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnionFixedArrayReadOnly as AllowFrom<TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, HeapObjectReference, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union_2::<HeapObjectReference, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedHeapObject, CastTraitsFixedArray, CastTraitsByteArray>);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnionFixedArrayReadOnly as AllowFrom<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, MaybeObject, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union_2::<MaybeObject, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedObject, CastTraitsFixedArray, CastTraitsByteArray>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    AllowFrom<TaggedUnionFixedArrayWeakSmi, Union<Smi, Weak<FixedArray>>, U, (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<FixedArray, Weak<T>>>
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnionFixedArrayWeakSmi) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, Weak<T>>>::allow_from_smi_union_tagged::<CastTraitsFixedArray, (), U>(
            value,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnionFixedArrayReadOnly as AllowFrom<TaggedUnionFixedArrayWeakSmi, Union<Smi, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakSmi) -> bool = Self::allow_from_smi_union_tagged::<CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, CastTraitsByteArray>);

impl<T: Copy, U: Copy>
    AllowFrom<TaggedUnionByteArrayWeakWeak, Union<Weak<FixedArray>, Weak<ByteArray>>, U, (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<FixedArray, Weak<T>>>
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnionByteArrayWeakWeak) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, Weak<T>>>::allow_from_fixed_array_weak_tagged::<
            CastTraitsFixedArray,
            (),
            U,
        >(value)
    }
}

rt::forward!(CastTraitsImplUnionFixedArrayReadOnly as AllowFrom<TaggedUnionByteArrayWeakWeak, Union<Weak<FixedArray>, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakWeak) -> bool = Self::allow_from_fixed_array_weak_tagged::<CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, CastTraitsByteArray>);

impl<T: Copy, U: Copy, V: Copy> AllowFrom<TaggedWeak<Weak<T>>, Weak<T>, V, (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<FixedArray, Weak<U>>>
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedWeak<Weak<T>>) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, Weak<U>>>::allow_from_weak_2::<T, CastTraitsFixedArray, (), V>(value)
    }
}

impl<T: Copy> AllowFrom<TaggedWeak<Weak<T>>, Weak<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnionFixedArrayReadOnly
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedWeak<Weak<T>>) -> bool {
        CastTraitsImplUnionFixedArrayReadOnly::allow_from_weak_2::<
            T,
            CastTraitsReadOnly<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            CastTraitsByteArray,
        >(value)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> AllowFrom<TaggedHeapObjectWeak, Weak<HeapObject>, U, (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<FixedArray, Weak<T>>>
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObjectWeak) -> bool {
        CastTraitsImplUnion::<Union<FixedArray, Weak<T>>>::allow_from_heap_object_weak_2::<CastTraitsFixedArray, (), U>(
            value,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnionFixedArrayReadOnly as AllowFrom<TaggedHeapObjectWeak, Weak<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedHeapObjectWeak) -> bool = Self::allow_from_heap_object_weak_2::<CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, CastTraitsByteArray>);
rt::forward!(CastTraitsImplUnion<Union<Smi, FixedArray>> as AllowFrom<TaggedUnionByteArrayWeakUnion, Union<FixedArray, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakUnion) -> bool = Self::allow_from_union::<FixedArray, Weak<ByteArray>, CastTraitsFixedArray, TaggedHeapObject, (), FixedArray, ByteArray>);
rt::forward!(CastTraitsImplUnion<Union<Smi, FixedArray>> as AllowFrom<TaggedUnionByteArrayWeakReadOnly, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakReadOnly) -> bool = Self::allow_from_union::<ReadOnly<FixedArray>, Weak<ByteArray>, CastTraitsFixedArray, TaggedHeapObject, (), ReadOnly<FixedArray>, ByteArray>);
rt::forward!(CastTraitsImplUnion<Union<Smi, FixedArray>> as AllowFrom<TaggedUnionFixedArrayWeakSmi, Union<Smi, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakSmi) -> bool = Self::allow_from_union::<Smi, Weak<FixedArray>, CastTraitsFixedArray, TaggedObject, (), Smi, FixedArray>);

impl<T: Copy>
    AllowFrom<
        TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        Union<Weak<FixedArray>, T>,
        (),
        (),
        false,
        (),
        (),
        (),
        (),
    > for CastTraitsImplUnion<Union<Smi, FixedArray>>
{
    #[inline(always)]
    unsafe fn allow_from(
        value: TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        CastTraitsImplUnion::<Union<Smi, FixedArray>>::allow_from_union::<
            Weak<FixedArray>,
            T,
            CastTraitsFixedArray,
            TaggedHeapObject,
            (),
            FixedArray,
            ByteArray,
        >(value)
    }
}

rt::forward!(CastTraitsImplUnion<Number> as AllowFrom<TaggedUnionByteArrayWeakUnion, Union<FixedArray, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakUnion) -> bool = Self::allow_from_union::<FixedArray, Weak<ByteArray>, CastTraitsHeapNumber, TaggedHeapObject, (), FixedArray, ByteArray>);
rt::forward!(CastTraitsImplUnion<Number> as AllowFrom<TaggedUnionByteArrayWeakReadOnly, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakReadOnly) -> bool = Self::allow_from_union::<ReadOnly<FixedArray>, Weak<ByteArray>, CastTraitsHeapNumber, TaggedHeapObject, (), ReadOnly<FixedArray>, ByteArray>);
rt::forward!(CastTraitsImplUnion<Number> as AllowFrom<TaggedUnionFixedArrayWeakSmi, Union<Smi, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakSmi) -> bool = Self::allow_from_union::<Smi, Weak<FixedArray>, CastTraitsHeapNumber, TaggedObject, (), Smi, FixedArray>);

impl<T: Copy>
    AllowFrom<
        TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        Union<Weak<FixedArray>, T>,
        (),
        (),
        false,
        (),
        (),
        (),
        (),
    > for CastTraitsImplUnion<Number>
{
    #[inline(always)]
    unsafe fn allow_from(
        value: TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        CastTraitsImplUnion::<Number>::allow_from_union::<
            Weak<FixedArray>,
            T,
            CastTraitsHeapNumber,
            TaggedHeapObject,
            (),
            FixedArray,
            ByteArray,
        >(value)
    }
}

rt::forward!(CastTraitsImplUnion<Union<Smi, ReadOnly<FixedArray>>> as AllowFrom<TaggedUnionByteArrayWeakUnion, Union<FixedArray, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakUnion) -> bool = Self::allow_from_union::<FixedArray, Weak<ByteArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedHeapObject, CastTraitsFixedArray, FixedArray, ByteArray>);
rt::forward!(CastTraitsImplUnion<Union<Smi, ReadOnly<FixedArray>>> as AllowFrom<TaggedUnionByteArrayWeakReadOnly, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakReadOnly) -> bool = Self::allow_from_union::<ReadOnly<FixedArray>, Weak<ByteArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedHeapObject, CastTraitsFixedArray, ReadOnly<FixedArray>, ByteArray>);
rt::forward!(CastTraitsImplUnion<Union<Smi, ReadOnly<FixedArray>>> as AllowFrom<TaggedUnionFixedArrayWeakSmi, Union<Smi, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakSmi) -> bool = Self::allow_from_union::<Smi, Weak<FixedArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedObject, CastTraitsFixedArray, Smi, FixedArray>);

impl<T: Copy>
    AllowFrom<
        TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        Union<Weak<FixedArray>, T>,
        (),
        (),
        false,
        (),
        (),
        (),
        (),
    > for CastTraitsImplUnion<Union<Smi, ReadOnly<FixedArray>>>
{
    #[inline(always)]
    unsafe fn allow_from(
        value: TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        CastTraitsImplUnion::<Union<Smi, ReadOnly<FixedArray>>>::allow_from_union::<
            Weak<FixedArray>,
            T,
            CastTraitsReadOnly<ReadOnly<FixedArray>>,
            TaggedHeapObject,
            CastTraitsFixedArray,
            FixedArray,
            ByteArray,
        >(value)
    }
}

rt::forward!(CastTraitsImplUnion<Union<Smi, FixedArray>> as AllowFrom<TaggedUnionFixedArrayWeakFixedArray, Union<FixedArray, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakFixedArray) -> bool = Self::allow_from_fixed_array_union::<CastTraitsFixedArray, ()>);
rt::forward!(CastTraitsImplUnion<Number> as AllowFrom<TaggedUnionFixedArrayWeakFixedArray, Union<FixedArray, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakFixedArray) -> bool = Self::allow_from_fixed_array_union::<CastTraitsHeapNumber, ()>);
rt::forward!(CastTraitsImplUnion<Union<Smi, ReadOnly<FixedArray>>> as AllowFrom<TaggedUnionFixedArrayWeakFixedArray, Union<FixedArray, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakFixedArray) -> bool = Self::allow_from_fixed_array_union::<CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(CastTraitsImplUnion<Union<Smi, FixedArray>> as AllowFrom<TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, HeapObjectReference, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union::<HeapObjectReference, CastTraitsFixedArray, TaggedHeapObject, ()>);
rt::forward!(CastTraitsImplUnion<Union<Smi, FixedArray>> as AllowFrom<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, MaybeObject, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union::<MaybeObject, CastTraitsFixedArray, TaggedObject, ()>);
rt::forward!(CastTraitsImplUnion<Number> as AllowFrom<TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, HeapObjectReference, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union::<HeapObjectReference, CastTraitsHeapNumber, TaggedHeapObject, ()>);
rt::forward!(CastTraitsImplUnion<Number> as AllowFrom<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, MaybeObject, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union::<MaybeObject, CastTraitsHeapNumber, TaggedObject, ()>);
rt::forward!(CastTraitsImplUnion<Union<Smi, ReadOnly<FixedArray>>> as AllowFrom<TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, HeapObjectReference, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union::<HeapObjectReference, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedHeapObject, CastTraitsFixedArray>);
rt::forward!(CastTraitsImplUnion<Union<Smi, ReadOnly<FixedArray>>> as AllowFrom<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, MaybeObject, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union::<MaybeObject, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedObject, CastTraitsFixedArray>);

impl<T: Copy> AllowFrom<TaggedWeak<Weak<T>>, Weak<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<Smi, FixedArray>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedWeak<Weak<T>>) -> bool {
        CastTraitsImplUnion::<Union<Smi, FixedArray>>::allow_from_weak::<T, CastTraitsFixedArray, ()>(value)
    }
}

impl<T: Copy> AllowFrom<TaggedWeak<Weak<T>>, Weak<T>, (), (), false, (), (), (), ()> for CastTraitsImplUnion<Number> {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedWeak<Weak<T>>) -> bool {
        CastTraitsImplUnion::<Number>::allow_from_weak::<T, CastTraitsHeapNumber, ()>(value)
    }
}

impl<T: Copy> AllowFrom<TaggedWeak<Weak<T>>, Weak<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<Smi, ReadOnly<FixedArray>>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedWeak<Weak<T>>) -> bool {
        CastTraitsImplUnion::<Union<Smi, ReadOnly<FixedArray>>>::allow_from_weak::<
            T,
            CastTraitsReadOnly<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<Union<Smi, FixedArray>> as AllowFrom<TaggedHeapObjectWeak, Weak<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedHeapObjectWeak) -> bool = Self::allow_from_heap_object_weak::<CastTraitsFixedArray, ()>);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<Number> as AllowFrom<TaggedHeapObjectWeak, Weak<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedHeapObjectWeak) -> bool = Self::allow_from_heap_object_weak::<CastTraitsHeapNumber, ()>);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<Union<Smi, ReadOnly<FixedArray>>> as AllowFrom<TaggedHeapObjectWeak, Weak<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedHeapObjectWeak) -> bool = Self::allow_from_heap_object_weak::<CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);

impl<U: Copy> AllowFrom<Tagged<U>, U, (), (), false, (), (), (), ()> for CastTraitsImplUnion<JSAny> {
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<U>) -> bool { CastTraitsImplUnion::<JSAny>::allow_from_tagged_2::<U>(value) }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<JSAny> as AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>: allow_from(value: TaggedClearedWeakValue) -> bool = Self::allow_from_js_any_cleared_weak_value);
rt::forward!(CastTraitsImplUnion<JSAny> as AllowFrom<TaggedHeapObject, HeapObject, (), (), false, (), (), (), ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_tagged::<HeapObject, TaggedHeapObject>);
rt::forward!(CastTraitsImplUnion<JSAny> as AllowFrom<TaggedObject, Object, (), (), false, (), (), (), ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from_tagged::<Object, TaggedObject>);

impl<T: Copy> AllowFrom<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<JSAny>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        CastTraitsImplUnion::<JSAny>::allow_from_read_only::<T>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<JSAny> as AllowFrom<TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>, ReadOnly<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>) -> bool = Self::allow_from_js_any_heap_object_read_only);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<JSAny> as AllowFrom<TaggedSmi, Smi, (), (), false, (), (), (), ()>: allow_from(value: TaggedSmi) -> bool = Self::allow_from_js_any_smi);

impl<T: Copy> AllowFrom<TaggedUnion<Union<T, ByteArray>>, Union<T, ByteArray>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<JSAny>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
        CastTraitsImplUnion::<JSAny>::allow_from_union::<T, ByteArray, TaggedHeapObject>(value)
    }
}

rt::forward!(CastTraitsImplUnion<JSAny> as AllowFrom<TaggedUnion<Union<Smi, FixedArray>, TaggedObject>, Union<Smi, FixedArray>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<Union<Smi, FixedArray>, TaggedObject>) -> bool = Self::allow_from_union::<Smi, FixedArray, TaggedObject>);
rt::forward!(CastTraitsImplUnion<JSAny> as AllowFrom<TaggedUnionByteArrayWeakUnion, Union<FixedArray, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakUnion) -> bool = Self::allow_from::<FixedArray, Weak<ByteArray>, TaggedHeapObject, FixedArray, ByteArray>);
rt::forward!(CastTraitsImplUnion<JSAny> as AllowFrom<TaggedUnionByteArrayWeakReadOnly, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakReadOnly) -> bool = Self::allow_from::<ReadOnly<FixedArray>, Weak<ByteArray>, TaggedHeapObject, ReadOnly<FixedArray>, ByteArray>);
rt::forward!(CastTraitsImplUnion<JSAny> as AllowFrom<TaggedUnionFixedArrayWeakSmi, Union<Smi, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakSmi) -> bool = Self::allow_from::<Smi, Weak<FixedArray>, TaggedObject, Smi, FixedArray>);

impl<T: Copy>
    AllowFrom<
        TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        Union<Weak<FixedArray>, T>,
        (),
        (),
        false,
        (),
        (),
        (),
        (),
    > for CastTraitsImplUnion<JSAny>
{
    #[inline(always)]
    unsafe fn allow_from(
        value: TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        CastTraitsImplUnion::<JSAny>::allow_from::<Weak<FixedArray>, T, TaggedHeapObject, FixedArray, ByteArray>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<JSAny> as AllowFrom<TaggedUnionFixedArrayWeakFixedArray, Union<FixedArray, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakFixedArray) -> bool = Self::allow_from_js_any_fixed_array);
rt::forward!(CastTraitsImplUnion<JSAny> as AllowFrom<TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, HeapObjectReference, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union::<HeapObjectReference, TaggedHeapObject>);
rt::forward!(CastTraitsImplUnion<JSAny> as AllowFrom<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, MaybeObject, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union::<MaybeObject, TaggedObject>);

impl<T: Copy> AllowFrom<TaggedWeak<Weak<T>>, Weak<T>, (), (), false, (), (), (), ()> for CastTraitsImplUnion<JSAny> {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedWeak<Weak<T>>) -> bool {
        CastTraitsImplUnion::<JSAny>::allow_from_weak::<T>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<JSAny> as AllowFrom<TaggedHeapObjectWeak, Weak<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedHeapObjectWeak) -> bool = Self::allow_from_js_any_heap_object_weak);

impl<U: Copy> AllowFrom<Tagged<U>, U, (), (), false, (), (), (), ()> for CastTraitsImplUnion<JSPrimitive> {
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<U>) -> bool {
        CastTraitsImplUnion::<JSPrimitive>::allow_from_tagged_2::<U>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<JSPrimitive> as AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>: allow_from(value: TaggedClearedWeakValue) -> bool = Self::allow_from_js_primitive_cleared_weak_value);
rt::forward!(CastTraitsImplUnion<JSPrimitive> as AllowFrom<TaggedHeapObject, HeapObject, (), (), false, (), (), (), ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_tagged::<HeapObject, TaggedHeapObject>);
rt::forward!(CastTraitsImplUnion<JSPrimitive> as AllowFrom<TaggedObject, Object, (), (), false, (), (), (), ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from_tagged::<Object, TaggedObject>);

impl<T: Copy> AllowFrom<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<JSPrimitive>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        CastTraitsImplUnion::<JSPrimitive>::allow_from_read_only::<T>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<JSPrimitive> as AllowFrom<TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>, ReadOnly<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>) -> bool = Self::allow_from_js_primitive_heap_object_read_only);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<JSPrimitive> as AllowFrom<TaggedSmi, Smi, (), (), false, (), (), (), ()>: allow_from(value: TaggedSmi) -> bool = Self::allow_from_js_primitive_smi);

impl<T: Copy> AllowFrom<TaggedUnion<Union<T, ByteArray>>, Union<T, ByteArray>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<JSPrimitive>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
        CastTraitsImplUnion::<JSPrimitive>::allow_from_union::<T, ByteArray, TaggedHeapObject>(value)
    }
}

rt::forward!(CastTraitsImplUnion<JSPrimitive> as AllowFrom<TaggedUnion<Union<Smi, FixedArray>, TaggedObject>, Union<Smi, FixedArray>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<Union<Smi, FixedArray>, TaggedObject>) -> bool = Self::allow_from_union::<Smi, FixedArray, TaggedObject>);
rt::forward!(CastTraitsImplUnion<JSPrimitive> as AllowFrom<TaggedUnionByteArrayWeakUnion, Union<FixedArray, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakUnion) -> bool = Self::allow_from::<FixedArray, Weak<ByteArray>, TaggedHeapObject, FixedArray, ByteArray>);
rt::forward!(CastTraitsImplUnion<JSPrimitive> as AllowFrom<TaggedUnionByteArrayWeakReadOnly, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakReadOnly) -> bool = Self::allow_from::<ReadOnly<FixedArray>, Weak<ByteArray>, TaggedHeapObject, ReadOnly<FixedArray>, ByteArray>);
rt::forward!(CastTraitsImplUnion<JSPrimitive> as AllowFrom<TaggedUnionFixedArrayWeakSmi, Union<Smi, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakSmi) -> bool = Self::allow_from::<Smi, Weak<FixedArray>, TaggedObject, Smi, FixedArray>);

impl<T: Copy>
    AllowFrom<
        TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        Union<Weak<FixedArray>, T>,
        (),
        (),
        false,
        (),
        (),
        (),
        (),
    > for CastTraitsImplUnion<JSPrimitive>
{
    #[inline(always)]
    unsafe fn allow_from(
        value: TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        CastTraitsImplUnion::<JSPrimitive>::allow_from::<Weak<FixedArray>, T, TaggedHeapObject, FixedArray, ByteArray>(
            value,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<JSPrimitive> as AllowFrom<TaggedUnionFixedArrayWeakFixedArray, Union<FixedArray, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakFixedArray) -> bool = Self::allow_from_js_primitive_fixed_array);
rt::forward!(CastTraitsImplUnion<JSPrimitive> as AllowFrom<TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, HeapObjectReference, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union::<HeapObjectReference, TaggedHeapObject>);
rt::forward!(CastTraitsImplUnion<JSPrimitive> as AllowFrom<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, MaybeObject, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union::<MaybeObject, TaggedObject>);

impl<T: Copy> AllowFrom<TaggedWeak<Weak<T>>, Weak<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<JSPrimitive>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedWeak<Weak<T>>) -> bool {
        CastTraitsImplUnion::<JSPrimitive>::allow_from_weak::<T>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<JSPrimitive> as AllowFrom<TaggedHeapObjectWeak, Weak<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedHeapObjectWeak) -> bool = Self::allow_from_js_primitive_heap_object_weak);

impl<U: Copy> AllowFrom<Tagged<U>, U, (), (), false, (), (), (), ()> for CastTraitsImplUnion<MaybeObject> {
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<U>) -> bool {
        CastTraitsImplUnion::<MaybeObject>::allow_from_tagged_2::<U>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<MaybeObject> as AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>: allow_from(value: TaggedClearedWeakValue) -> bool = Self::allow_from_maybe_object_cleared_weak_value);
rt::forward!(CastTraitsImplUnion<MaybeObject> as AllowFrom<TaggedHeapObject, HeapObject, (), (), false, (), (), (), ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_tagged::<HeapObject, TaggedHeapObject>);
rt::forward!(CastTraitsImplUnion<MaybeObject> as AllowFrom<TaggedObject, Object, (), (), false, (), (), (), ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from_tagged::<Object, TaggedObject>);

impl<T: Copy> AllowFrom<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<MaybeObject>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        CastTraitsImplUnion::<MaybeObject>::allow_from_read_only::<T>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<MaybeObject> as AllowFrom<TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>, ReadOnly<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>) -> bool = Self::allow_from_maybe_object_heap_object_read_only);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<MaybeObject> as AllowFrom<TaggedSmi, Smi, (), (), false, (), (), (), ()>: allow_from(value: TaggedSmi) -> bool = Self::allow_from_maybe_object_smi);

impl<T: Copy> AllowFrom<TaggedUnion<Union<T, ByteArray>>, Union<T, ByteArray>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<MaybeObject>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
        CastTraitsImplUnion::<MaybeObject>::allow_from_union::<T, ByteArray, TaggedHeapObject>(value)
    }
}

rt::forward!(CastTraitsImplUnion<MaybeObject> as AllowFrom<TaggedUnion<Union<Smi, FixedArray>, TaggedObject>, Union<Smi, FixedArray>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<Union<Smi, FixedArray>, TaggedObject>) -> bool = Self::allow_from_union::<Smi, FixedArray, TaggedObject>);
rt::forward!(CastTraitsImplUnion<MaybeObject> as AllowFrom<TaggedUnionByteArrayWeakUnion, Union<FixedArray, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakUnion) -> bool = Self::allow_from::<FixedArray, Weak<ByteArray>, FixedArray>);
rt::forward!(CastTraitsImplUnion<MaybeObject> as AllowFrom<TaggedUnionByteArrayWeakReadOnly, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakReadOnly) -> bool = Self::allow_from::<ReadOnly<FixedArray>, Weak<ByteArray>, ReadOnly<FixedArray>>);
rt::forward!(CastTraitsImplUnion<MaybeObject> as AllowFrom<TaggedUnionByteArray, Union<Weak<FixedArray>, ByteArray>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArray) -> bool = Self::allow_from::<Weak<FixedArray>, ByteArray, FixedArray>);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<MaybeObject> as AllowFrom<TaggedUnionFixedArrayWeakFixedArray, Union<FixedArray, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakFixedArray) -> bool = Self::allow_from_maybe_object_fixed_array_union);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<MaybeObject> as AllowFrom<TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, HeapObjectReference, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union::<HeapObjectReference, TaggedHeapObject>);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<MaybeObject> as AllowFrom<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, MaybeObject, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union::<MaybeObject, TaggedObject>);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<MaybeObject> as AllowFrom<TaggedUnionFixedArrayWeakSmi, Union<Smi, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakSmi) -> bool = Self::allow_from_maybe_object_smi_union);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<MaybeObject> as AllowFrom<TaggedUnionByteArrayWeakWeak, Union<Weak<FixedArray>, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakWeak) -> bool = Self::allow_from_maybe_object_fixed_array_weak);

impl<T: Copy> AllowFrom<TaggedWeak<Weak<T>>, Weak<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<MaybeObject>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedWeak<Weak<T>>) -> bool {
        CastTraitsImplUnion::<MaybeObject>::allow_from_weak::<T>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<MaybeObject> as AllowFrom<TaggedHeapObjectWeak, Weak<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedHeapObjectWeak) -> bool = Self::allow_from_maybe_object_heap_object_weak);
rt::forward!(CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>> as AllowFrom<TaggedUnionByteArrayWeakUnion, Union<FixedArray, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakUnion) -> bool = Self::allow_from_union_5::<FixedArray, Weak<ByteArray>>);
rt::forward!(CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>> as AllowFrom<TaggedUnionByteArrayWeakReadOnly, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakReadOnly) -> bool = Self::allow_from_union_5::<ReadOnly<FixedArray>, Weak<ByteArray>>);
rt::forward!(CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>> as AllowFrom<TaggedUnionByteArray, Union<Weak<FixedArray>, ByteArray>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArray) -> bool = Self::allow_from_union_5::<Weak<FixedArray>, ByteArray>);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>> as AllowFrom<TaggedUnionFixedArrayWeakFixedArray, Union<FixedArray, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakFixedArray) -> bool = Self::allow_from_smi_union_fixed_array_union);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>> as AllowFrom<TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, HeapObjectReference, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union_3::<HeapObjectReference>);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>> as AllowFrom<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, MaybeObject, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union_3::<MaybeObject>);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>> as AllowFrom<TaggedUnionFixedArrayWeakSmi, Union<Smi, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakSmi) -> bool = Self::allow_from_tagged_union_3::<Union<Smi, Weak<FixedArray>>>);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>> as AllowFrom<TaggedUnionByteArrayWeakWeak, Union<Weak<FixedArray>, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakWeak) -> bool = Self::allow_from_smi_union_fixed_array_weak);

impl<T: Copy> AllowFrom<TaggedWeak<Weak<T>>, Weak<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedWeak<Weak<T>>) -> bool {
        CastTraitsImplUnion::<Union<Smi, Weak<FixedArray>>>::allow_from_weak_3::<T>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>> as AllowFrom<TaggedHeapObjectWeak, Weak<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedHeapObjectWeak) -> bool = Self::allow_from_smi_union_heap_object);

impl<U: Copy> AllowFrom<Tagged<U>, U, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>>
{
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<U>) -> bool {
        CastTraitsImplUnion::<Union<Weak<FixedArray>, ByteArray>>::allow_from_tagged_2::<U>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>> as AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>: allow_from(value: TaggedClearedWeakValue) -> bool = Self::allow_from_fixed_array_weak_cleared_weak_value);

impl<T: Copy> AllowFrom<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        CastTraitsImplUnion::<Union<Weak<FixedArray>, ByteArray>>::allow_from_read_only_2::<T>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>> as AllowFrom<TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>, ReadOnly<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>) -> bool = Self::allow_from_fixed_array_weak_heap_object_read_only);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>> as AllowFrom<TaggedSmi, Smi, (), (), false, (), (), (), ()>: allow_from(value: TaggedSmi) -> bool = Self::allow_from_fixed_array_weak_smi_tagged);

impl<T: Copy> AllowFrom<TaggedUnion<Union<T, ByteArray>>, Union<T, ByteArray>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
        CastTraitsImplUnion::<Union<Weak<FixedArray>, ByteArray>>::allow_from_union_4::<T, ByteArray, TaggedHeapObject>(
            value,
        )
    }
}

rt::forward!(CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>> as AllowFrom<TaggedUnion<Union<Smi, FixedArray>, TaggedObject>, Union<Smi, FixedArray>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<Union<Smi, FixedArray>, TaggedObject>) -> bool = Self::allow_from_union_4::<Smi, FixedArray, TaggedObject>);
rt::forward!(CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>> as AllowFrom<TaggedUnionByteArrayWeakUnion, Union<FixedArray, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakUnion) -> bool = Self::allow_from_union::<FixedArray, Weak<ByteArray>, FixedArray>);
rt::forward!(CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>> as AllowFrom<TaggedUnionByteArrayWeakReadOnly, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakReadOnly) -> bool = Self::allow_from_union::<ReadOnly<FixedArray>, Weak<ByteArray>, ReadOnly<FixedArray>>);
rt::forward!(CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>> as AllowFrom<TaggedUnionByteArray, Union<Weak<FixedArray>, ByteArray>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArray) -> bool = Self::allow_from_union::<Weak<FixedArray>, ByteArray, FixedArray>);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>> as AllowFrom<TaggedUnionFixedArrayWeakFixedArray, Union<FixedArray, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakFixedArray) -> bool = Self::allow_from_fixed_array_weak_fixed_array_union);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>> as AllowFrom<TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, HeapObjectReference, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union::<HeapObjectReference, TaggedHeapObject>);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>> as AllowFrom<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, MaybeObject, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union::<MaybeObject, TaggedObject>);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>> as AllowFrom<TaggedUnionFixedArrayWeakSmi, Union<Smi, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakSmi) -> bool = Self::allow_from_fixed_array_weak_smi_union);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>> as AllowFrom<TaggedUnionByteArrayWeakWeak, Union<Weak<FixedArray>, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakWeak) -> bool = Self::allow_from_fixed_array_weak_fixed_array_weak);

impl<T: Copy> AllowFrom<TaggedWeak<Weak<T>>, Weak<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedWeak<Weak<T>>) -> bool {
        CastTraitsImplUnion::<Union<Weak<FixedArray>, ByteArray>>::allow_from_weak::<T>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>> as AllowFrom<TaggedHeapObjectWeak, Weak<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedHeapObjectWeak) -> bool = Self::allow_from_fixed_array_weak_heap_object_weak);
rt::forward!(CastTraitsImplUnionFixedArrayWeak as AllowFrom<TaggedUnionByteArrayWeakUnion, Union<FixedArray, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakUnion) -> bool = Self::allow_from_union::<FixedArray, Weak<ByteArray>>);
rt::forward!(CastTraitsImplUnionFixedArrayWeak as AllowFrom<TaggedUnionByteArrayWeakReadOnly, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakReadOnly) -> bool = Self::allow_from_union::<ReadOnly<FixedArray>, Weak<ByteArray>>);
rt::forward!(CastTraitsImplUnionFixedArrayWeak as AllowFrom<TaggedUnionByteArray, Union<Weak<FixedArray>, ByteArray>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArray) -> bool = Self::allow_from_union::<Weak<FixedArray>, ByteArray>);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnionFixedArrayWeak as AllowFrom<TaggedUnionFixedArrayWeakFixedArray, Union<FixedArray, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakFixedArray) -> bool = Self::allow_from_fixed_array_weak_byte_array_fixed_array_union);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnionFixedArrayWeak as AllowFrom<TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, HeapObjectReference, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union::<HeapObjectReference>);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnionFixedArrayWeak as AllowFrom<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, MaybeObject, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool = Self::allow_from_tagged_union::<MaybeObject>);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnionFixedArrayWeak as AllowFrom<TaggedUnionFixedArrayWeakSmi, Union<Smi, Weak<FixedArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionFixedArrayWeakSmi) -> bool = Self::allow_from_tagged_union::<Union<Smi, Weak<FixedArray>>>);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnionFixedArrayWeak as AllowFrom<TaggedUnionByteArrayWeakWeak, Union<Weak<FixedArray>, Weak<ByteArray>>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnionByteArrayWeakWeak) -> bool = Self::allow_from_fixed_array_weak_byte_array_fixed_array_weak);

impl<T: Copy> AllowFrom<TaggedWeak<Weak<T>>, Weak<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnionFixedArrayWeak
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedWeak<Weak<T>>) -> bool {
        CastTraitsImplUnionFixedArrayWeak::allow_from_weak::<T>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnionFixedArrayWeak as AllowFrom<TaggedHeapObjectWeak, Weak<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedHeapObjectWeak) -> bool = Self::allow_from_fixed_array_weak_byte_array_heap_object);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImplClearedWeakValue {
    pub _empty: u8,
}

impl CastTraitsImplClearedWeakValue {
    #[inline]
    pub unsafe fn allow_from<U: Copy>(value: Tagged<U>) -> bool { value.base.base.is_cleared_strong() }

    #[inline]
    pub unsafe fn allow_from_read_only<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        value.base.base.base.is_cleared_strong()
    }

    #[inline]
    pub unsafe fn allow_from_union_union<T: Copy>(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
        value.base.base.is_cleared_strong()
    }

    #[inline]
    pub unsafe fn allow_from_union_tagged<U: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        value.is_cleared_weak()
    }

    #[inline]
    pub unsafe fn allow_from_weak<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool { value.is_cleared_weak() }
}

impl<U: Copy> AllowFrom<Tagged<U>, U, (), (), false, (), (), (), ()> for CastTraitsImplClearedWeakValue {
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<U>) -> bool { CastTraitsImplClearedWeakValue::allow_from::<U>(value) }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplClearedWeakValue as AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>: allow_from(value: TaggedClearedWeakValue) -> bool = Self::allow_from_cleared_weak_value);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplClearedWeakValue as AllowFrom<TaggedHeapObject, HeapObject, (), (), false, (), (), (), ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplClearedWeakValue as AllowFrom<TaggedObject, Object, (), (), false, (), (), (), ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from_object);

impl<T: Copy> AllowFrom<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplClearedWeakValue
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        CastTraitsImplClearedWeakValue::allow_from_read_only::<T>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplClearedWeakValue as AllowFrom<TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>, ReadOnly<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>) -> bool = Self::allow_from_heap_object_read_only);
#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplClearedWeakValue as AllowFrom<TaggedSmi, Smi, (), (), false, (), (), (), ()>: allow_from(value: TaggedSmi) -> bool = Self::allow_from_smi);

impl<T: Copy> AllowFrom<TaggedUnion<Union<T, ByteArray>>, Union<T, ByteArray>, (), (), false, (), (), (), ()>
    for CastTraitsImplClearedWeakValue
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
        CastTraitsImplClearedWeakValue::allow_from_union_union::<T>(value)
    }
}

impl<U: Copy>
    AllowFrom<
        TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        U,
        (),
        (),
        false,
        (),
        (),
        (),
        (),
    > for CastTraitsImplClearedWeakValue
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>) -> bool {
        CastTraitsImplClearedWeakValue::allow_from_union_tagged::<U>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplClearedWeakValue as AllowFrom<TaggedUnion<Union<Smi, FixedArray>, TaggedObject>, Union<Smi, FixedArray>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<Union<Smi, FixedArray>, TaggedObject>) -> bool = Self::allow_from_smi_union);

impl<T: Copy> AllowFrom<TaggedWeak<Weak<T>>, Weak<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplClearedWeakValue
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedWeak<Weak<T>>) -> bool {
        CastTraitsImplClearedWeakValue::allow_from_weak::<T>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplClearedWeakValue as AllowFrom<TaggedHeapObjectWeak, Weak<HeapObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedHeapObjectWeak) -> bool = Self::allow_from_heap_object_weak);

/// ReadOnly<T> is a strong predicate on T, so it is a plain CastTraits
/// specialization and goes through the primary CastTraitsImpl.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsReadOnly<To> {
    pub _empty: u8,
    pub _of: PhantomData<To>,
}

impl<T: Copy> CastTraitsReadOnly<ReadOnly<T>> {
    #[inline]
    pub unsafe fn allow_from<U: Copy>(value: TaggedObject) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        value.is_heap_object_strong() && Self::allow_from_heap_object::<U>(unchecked_cast(value))
    }
}

impl<T: Copy, U: Copy> heap_layout::AllowFrom<TaggedObject, U> for CastTraitsReadOnly<ReadOnly<T>>
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsReadOnly::<ReadOnly<T>>::allow_from::<U>(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsObject {
    pub _empty: u8,
}

impl CastTraitsObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { true }
}

rt::forward!(CastTraitsObject as heap_layout::AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsSmi {
    pub _empty: u8,
}

impl CastTraitsSmi {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { value.is_smi() }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { false }
}

rt::forward!(CastTraitsSmi as heap_layout::AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsSmi as heap_layout::AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsHeapObject {
    pub _empty: u8,
}

impl CastTraitsHeapObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { value.is_heap_object_strong() }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { true }
}

rt::forward!(CastTraitsHeapObject as heap_layout::AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsHeapObject as heap_layout::AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);
