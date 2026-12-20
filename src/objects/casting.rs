// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/casting.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::check;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::handles::handles;
use crate::src::handles::handles::{
    DirectHandle, Handle, UncheckedCast, is_direct_handle, is_direct_handle_heap_object, is_direct_handle_in_state,
    is_direct_handle_object, is_direct_handle_union, unchecked_cast_direct_handle,
};
use crate::src::heap::{heap_layout, large_page};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::objects::{module, tagged};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::arguments::JSArgumentsObject;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{ContextCell, NativeContext};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{FixedArray, TrustedFixedArray};
use crate::src::objects::fixed_primitive_array::{ByteArray, TrustedByteArray};
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    CastTraitsAccessorPair, CastTraitsArrayBoilerplateDescription, CastTraitsByteArray,
    CastTraitsExternalOneByteString, CastTraitsFixedArray, CastTraitsFreeSpace, CastTraitsHeapNumber,
    CastTraitsInternalizedString, CastTraitsJSProxy, CastTraitsMap, CastTraitsName,
    CastTraitsPrototypeSharedClosureInfo, CastTraitsRegExpDataWrapper, CastTraitsScopeInfo, CastTraitsScript,
    CastTraitsSeqOneByteString, CastTraitsSlicedString, CastTraitsString, CastTraitsSymbol, CastTraitsThinString,
    CastTraitsTuple2, HeapObject,
};
use crate::src::objects::hole::{Hole, OptimizedOut, TheHole};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array::{JSArray, JSArrayIterator};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSTypedArray};
use crate::src::objects::js_collection::{JSMap, JSMapIterator, JSSet, JSSetIterator, JSWeakMap, JSWeakSet};
use crate::src::objects::js_function::{
    JSBoundFunction, JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction, JSWrappedFunction,
};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSDate, JSGlobalObject, JSGlobalProxy, JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::{JSRegExp, RegExpData, RegExpDataWrapper};
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, PrototypeSharedClosureInfo,
};
use crate::src::objects::managed::CppGCManaged;
use crate::src::objects::map::{CastTraitsExtendedMap, ExtendedMap, Map};
use crate::src::objects::module::{
    CastTraitsInState, Module, ModuleInState, ModuleInStateLinkingSourceTextModule, ModuleStatus,
};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{
    CastTraitsAllocationSite, CastTraitsBigInt, CastTraitsBoolean, CastTraitsBytecodeArray, CastTraitsCode,
    CastTraitsContextCell, CastTraitsCppGCManagedBase, CastTraitsDataHandler, CastTraitsHole,
    CastTraitsInstructionStream, CastTraitsInterpreterData, CastTraitsJSArgumentsObject, CastTraitsJSArray,
    CastTraitsJSArrayBuffer, CastTraitsJSArrayIterator, CastTraitsJSBoundFunction, CastTraitsJSDate,
    CastTraitsJSFunction, CastTraitsJSFunctionOrBoundFunctionOrWrappedFunction, CastTraitsJSGeneratorObject,
    CastTraitsJSGlobalObject, CastTraitsJSGlobalProxy, CastTraitsJSMap, CastTraitsJSMapIterator, CastTraitsJSObject,
    CastTraitsJSPrimitiveWrapper, CastTraitsJSPromise, CastTraitsJSReceiver, CastTraitsJSRegExp, CastTraitsJSSet,
    CastTraitsJSSetIterator, CastTraitsJSTypedArray, CastTraitsJSWeakMap, CastTraitsJSWeakSet,
    CastTraitsJSWrappedFunction, CastTraitsModule, CastTraitsNativeContext, CastTraitsObjectBoilerplateDescription,
    CastTraitsOptimizedOut, CastTraitsRegExpData, CastTraitsSharedFunctionInfo, CastTraitsSourceTextModule,
    CastTraitsTemplateInfo, CastTraitsTheHole, CastTraitsTrustedByteArray, CastTraitsTrustedFixedArray,
    CastTraitsUncompiledDataWithPreparseData, CastTraitsWasmFuncRef, CastTraitsWasmImportData,
    CastTraitsWasmInstanceObject, CastTraitsWasmModuleObject, CastTraitsWasmNull, CastTraitsWasmObject,
    CastTraitsWasmTrustedInstanceData, Object,
};
use crate::src::objects::oddball::{
    Boolean, CastTraitsFalse, CastTraitsNull, CastTraitsOddball, CastTraitsTrue, CastTraitsUndefined, False, Null,
    Oddball, True, Undefined,
};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{InterpreterData, SharedFunctionInfo, UncompiledDataWithPreparseData};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{
    ExternalOneByteString, InternalizedString, SeqOneByteString, SlicedString, String, ThinString,
};
use crate::src::objects::struct_::{AccessorPair, Tuple2};
use crate::src::objects::tagged::{
    ClearedWeakValue, ReadOnly, Tagged, TaggedByteArrayReadOnly, TaggedClearedWeakValue, TaggedFixedArrayReadOnly,
    TaggedFixedArrayReadOnlyUnion, TaggedFixedArrayUnionByteArray, TaggedFixedArrayUnionByteArrayWeak,
    TaggedFixedArrayUnionFixedArray, TaggedFixedArrayWeakUnionByteArray, TaggedFixedArrayWeakUnionByteArrayWeak,
    TaggedHeapObject, TaggedHeapObjectReadOnly, TaggedHeapObjectReference, TaggedHeapObjectWeak, TaggedMaybeObject,
    TaggedObject, TaggedReadOnly, TaggedSmi, TaggedSmiUnionFixedArray, TaggedSmiUnionFixedArrayWeak,
    TaggedSmiUnionTrustedObject, TaggedUnion, TaggedWeak, Weak, make_strong, make_strong_union,
};
use crate::src::objects::tagged_impl::{New, TaggedImpl};
use crate::src::objects::templates::TemplateInfo;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{
    Union, UnionByteArrayFixedArrayReadOnly, UnionByteArrayFixedArrayWeak, UnionByteArrayWeakFixedArray,
    UnionByteArrayWeakFixedArrayReadOnly, UnionByteArrayWeakFixedArrayWeak, UnionBytecodeArray,
    UnionFixedArrayReadOnly, UnionFixedArrayWeakFixedArray, UnionFixedArrayWeakSmi, UnionHeapNumberBigInt,
    UnionHeapNumberBigInt_2, UnionHeapObject, UnionHeapObjectWeakHeapObject, UnionInterpreterData,
};
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::sandbox::outside_sandbox;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_objects::{
    WasmFuncRef, WasmImportData, WasmInstanceObject, WasmModuleObject, WasmNull, WasmObject, WasmTrustedInstanceData,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::objects::casting;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::objects::casting::{
    is_fixed_array_union_fixed_array, is_fixed_array_union_fixed_array_2, is_fixed_array_union_js_any,
    is_fixed_array_union_js_primitive, is_fixed_array_union_maybe_object, is_fixed_array_union_smi,
    is_fixed_array_weak_union_fixed_array, is_fixed_array_weak_union_fixed_array_2,
    is_fixed_array_weak_union_maybe_object, is_fixed_array_weak_union_smi, is_heap_object_read_only_fixed_array,
    is_heap_object_weak_fixed_array, is_heap_object_weak_fixed_array_2, is_heap_object_weak_smi,
    is_heap_object_weak_smi_union, is_smi_union_fixed_array, is_smi_union_maybe_object,
};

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
    pub _of: std::marker::PhantomData<T>,
}

pub type CastTraitsImplSourceTextModuleLinked =
    CastTraitsImpl<ModuleInState<SourceTextModule, { ModuleStatus::Linked as i32 }>>;

pub type CastTraitsImplSourceTextModulePreLinking =
    CastTraitsImpl<ModuleInState<SourceTextModule, { ModuleStatus::PreLinking as i32 }>>;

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
        value: TaggedHeapObjectReadOnly,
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
    pub unsafe fn allow_from_union_union_tagged<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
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
            .base
            .is_strong_or_smi::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK }>()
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
            unchecked_cast_union_3::<U, TaggedUnion<Union<Y, Z>, W>>(value).base,
        )
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_fixed_array<U: Copy, V: Copy>(value: TaggedFixedArrayUnionFixedArray) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value
            .base
            .is_strong_or_smi::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK }>()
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
            unchecked_cast_union_3::<UnionFixedArrayWeakFixedArray, Tagged<FixedArray>>(value).base,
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
            .base
            .is_strong_or_smi::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK }>()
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
        <V as heap_layout::AllowFrom<W, X>>::allow_from(unchecked_cast_union_3::<U, W>(value))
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
            .base
            .base
            .is_strong_or_smi::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK }>()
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
        <V as heap_layout::AllowFrom<TaggedHeapObject, W>>::allow_from(unchecked_cast_weak::<U, Tagged<U>>(value).base)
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
            .base
            .is_strong_or_smi::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK }>()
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
    pub unsafe fn allow_from_3<U: Copy>(value: Tagged<U>) -> bool
    where
        CastTraitsInState<T>: module::AllowFrom<U>,
    {
        <CastTraitsInState<T> as module::AllowFrom<U>>::allow_from(value)
    }
}

impl CastTraitsImpl<Object> {
    #[inline]
    pub unsafe fn allow_from_4<U: Copy>(value: Tagged<U>) -> bool {
        CastTraitsObject::allow_from(TaggedObject::from_tagged_impl(value.base.base))
    }

    #[inline]
    pub unsafe fn allow_from_read_only_2<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        CastTraitsObject::allow_from(TaggedObject::from_tagged_impl(value.base.base.base))
    }

    #[inline]
    pub unsafe fn allow_from_union_union_tagged_2<T: Copy>(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
        CastTraitsObject::allow_from(TaggedObject::from_tagged_impl(value.base.base))
    }

    #[inline]
    pub unsafe fn allow_from_union_union_tagged_3<T: Copy, U: Copy, V: Copy>(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value
            .base
            .is_strong_or_smi::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK }>()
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
            unchecked_cast_union_3::<Union<T, U>, TaggedUnion<Union<V, ByteArray>>>(value).base.base,
        ))
    }

    #[inline]
    pub unsafe fn allow_from_weak_2<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value
            .base
            .base
            .is_strong_or_smi::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK }>()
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
            unchecked_cast_weak::<T, Tagged<T>>(value).base.base,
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
        value.base.is_smi()
    }

    #[inline]
    pub unsafe fn allow_from_weak_2<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        // A weak-tagged word is never Smi-tagged, so no strength check needed.
        value.base.is_smi()
    }
}

pub trait AllowFrom<T, U, V, W, const N: bool, X, Y, Z, T2>: Sized {
    unsafe fn allow_from(value: T) -> bool;
}

impl<U: Copy, T: Copy, T_2: Copy, V: Copy, W: Copy> AllowFrom<U, T, V, W, false, (), (), (), ()> for CastTraitsImpl<T_2>
where
    V: heap_layout::AllowFrom<U, W>,
{
    #[inline(always)]
    unsafe fn allow_from(value: U) -> bool { CastTraitsImpl::<T_2>::allow_from::<U, V, W>(value) }
}

/// `Is<T>(value)` checks membership in T, including reference strength.
#[inline]
pub unsafe fn is<
    T: Copy,
    U: Copy,
    U_2: Copy,
    V: Copy,
    W: Copy,
    const N: bool,
    X: Copy,
    Y: Copy,
    Z: Copy,
    const M: bool,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    T2_4: Copy,
>(
    value: T,
) -> bool
where
    U: AllowFrom<T, U_2, Y, Z, M, T2, T2_2, T2_3, T2_4>,
{
    <U as AllowFrom<T, U_2, Y, Z, M, T2, T2_2, T2_3, T2_4>>::allow_from(value)
}

pub trait Is<T, U, V, W, X, Y, Z, T2, const N: bool>: Sized {
    unsafe fn is(value: Self) -> bool;
}

#[inline]
pub unsafe fn is_2<U: Copy, T: Copy, T_2: Copy, V: Copy, W: Copy>(value: Tagged<U, T>) -> bool
where
    V: heap_layout::AllowFrom<T, W>,
{
    CastTraitsImpl::<T_2>::allow_from_2::<U, T, V, W>(value)
}

#[inline]
pub unsafe fn is_cleared_weak_value<T: Copy>(value: TaggedClearedWeakValue) -> bool {
    CastTraitsImpl::<T>::allow_from_cleared_weak_value(value)
}

#[inline]
pub unsafe fn is_read_only<T: Copy, T_2: Copy, U: Copy, V: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    CastTraitsImpl::<T_2>::allow_from_read_only::<T, U, V>(value)
}

#[inline]
pub unsafe fn is_heap_object_read_only<T: Copy, U: Copy, V: Copy>(value: TaggedHeapObjectReadOnly) -> bool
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
pub unsafe fn is_union_tagged<U: Copy, T: Copy, T_2: Copy, V: Copy, W: Copy>(value: TaggedUnion<U, T>) -> bool
where
    V: heap_layout::AllowFrom<T, W>,
{
    CastTraitsImpl::<T_2>::allow_from_union_tagged::<U, T, V, W>(value)
}

#[inline]
pub unsafe fn is_union_union_tagged<U: Copy, T: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    V: heap_layout::AllowFrom<W, X>,
    TaggedUnion<Union<Y, Z>, W>: New<usize>,
{
    CastTraitsImpl::<T>::allow_from_union_union_tagged::<U, V, W, X, Y, Z>(value)
}

#[inline]
pub unsafe fn is_fixed_array<T: Copy, U: Copy, V: Copy>(value: TaggedFixedArrayUnionFixedArray) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    CastTraitsImpl::<T>::allow_from_fixed_array_fixed_array::<U, V>(value)
}

#[inline]
pub unsafe fn is_union_tagged_2<U: Copy, T: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    V: heap_layout::AllowFrom<W, X>,
    W: New<usize>,
{
    CastTraitsImpl::<T>::allow_from_union_tagged_2::<U, V, W, X>(value)
}

#[inline]
pub unsafe fn is_weak<T: Copy, T_2: Copy, U: Copy, V: Copy>(value: TaggedWeak<Weak<T>>) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    CastTraitsImpl::<T_2>::allow_from_weak::<T, U, V>(value)
}

#[inline]
pub unsafe fn is_heap_object_weak<T: Copy, U: Copy, V: Copy>(value: TaggedHeapObjectWeak) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    CastTraitsImpl::<T>::allow_from_heap_object_weak_heap_object::<U, V>(value)
}

#[inline]
pub unsafe fn is_in_state<U: Copy, T: Copy>(value: Tagged<U>) -> bool
where
    CastTraitsInState<T>: module::AllowFrom<U>,
{
    CastTraitsImpl::<T>::allow_from_3::<U>(value)
}

#[inline]
pub unsafe fn is_object<U: Copy>(value: Tagged<U>) -> bool { CastTraitsImpl::<Object>::allow_from_4::<U>(value) }

#[inline]
pub unsafe fn is_object_read_only<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
    CastTraitsImpl::<Object>::allow_from_read_only_2::<T>(value)
}

#[inline]
pub unsafe fn is_object_union<T: Copy>(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
    CastTraitsImpl::<Object>::allow_from_union_union_tagged_2::<T>(value)
}

#[inline]
pub unsafe fn is_object_union_2<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    CastTraitsImpl::<Object>::allow_from_union_union_tagged_3::<T, U, V>(value)
}

#[inline]
pub unsafe fn is_object_weak<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
    CastTraitsImpl::<Object>::allow_from_weak_2::<T>(value)
}

#[inline]
pub unsafe fn is_smi_union<U: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    CastTraitsImpl::<Smi>::allow_from_union_tagged_3::<U>(value)
}

#[inline]
pub unsafe fn is_smi_weak<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
    CastTraitsImpl::<Smi>::allow_from_weak_2::<T>(value)
}

#[inline]
pub unsafe fn is_union_union_union_tagged<U: Copy, T: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
    value: TaggedUnion<U, T>,
) -> bool
where
    X: heap_layout::AllowFrom<T, Y>,
    Z: heap_layout::AllowFrom<T, T2>,
{
    CastTraitsImplUnion::<Union<V, W>>::allow_from_union_tagged::<U, T, X, Y, Z, T2>(value)
}

#[inline]
pub unsafe fn is_union<U: Copy, T: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(value: Tagged<U>) -> bool
where
    W: heap_layout::AllowFrom<TaggedHeapObject, X>,
    Y: heap_layout::AllowFrom<TaggedHeapObject, Z>,
{
    CastTraitsImplUnion::<Union<T, V>>::allow_from_tagged::<U, W, X, Y, Z>(value)
}

#[inline]
pub unsafe fn is_union_cleared_weak_value<T: Copy, U: Copy>(value: TaggedClearedWeakValue) -> bool {
    CastTraitsImplUnion::<Union<T, U>>::allow_from_cleared_weak_value(value)
}

#[inline]
pub unsafe fn is_union_read_only<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
    value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
) -> bool
where
    W: heap_layout::AllowFrom<TaggedHeapObject, X>,
    Y: heap_layout::AllowFrom<TaggedHeapObject, Z>,
{
    CastTraitsImplUnion::<Union<U, V>>::allow_from_read_only_tagged::<T, W, X, Y, Z>(value)
}

#[inline]
pub unsafe fn is_union_heap_object_read_only<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    value: TaggedHeapObjectReadOnly,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    X: heap_layout::AllowFrom<TaggedHeapObject, Y>,
{
    CastTraitsImplUnion::<Union<T, U>>::allow_from_heap_object_read_only_tagged::<V, W, X, Y>(value)
}

#[inline]
pub unsafe fn is_union_smi<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(value: TaggedSmi) -> bool
where
    V: heap_layout::AllowFrom<TaggedObject, W>,
    X: heap_layout::AllowFrom<TaggedObject, Y>,
{
    CastTraitsImplUnion::<Union<T, U>>::allow_from_smi_tagged::<V, W, X, Y>(value)
}

#[inline]
pub unsafe fn is_union_union_union_tagged_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    W: heap_layout::AllowFrom<X, Y>,
    TaggedUnion<Union<Z, T2>, X>: New<usize>,
    CastTraitsByteArray: heap_layout::AllowFrom<X, ()>,
{
    CastTraitsImplUnion::<Union<V, ByteArray>>::allow_from_union_tagged_2::<T, U, W, X, Y, Z, T2>(value)
}

#[inline]
pub unsafe fn is_union_fixed_array_union<T: Copy, U: Copy, V: Copy>(value: TaggedFixedArrayUnionFixedArray) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    CastTraitsImplUnion::<Union<T, ByteArray>>::allow_from_fixed_array_union_tagged::<U, V>(value)
}

#[inline]
pub unsafe fn is_union_union_tagged_2<U: Copy, T: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    V: heap_layout::AllowFrom<W, X>,
    W: New<usize>,
    CastTraitsByteArray: heap_layout::AllowFrom<W, ()>,
{
    CastTraitsImplUnion::<Union<T, ByteArray>>::allow_from_tagged_union::<U, V, W, X>(value)
}

#[inline]
pub unsafe fn is_union_weak<T: Copy, U: Copy, V: Copy, W: Copy>(value: TaggedWeak<Weak<T>>) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
{
    CastTraitsImplUnion::<Union<U, ByteArray>>::allow_from_weak_tagged::<T, V, W>(value)
}

#[inline]
pub unsafe fn is_union_heap_object_weak<T: Copy, U: Copy, V: Copy>(value: TaggedHeapObjectWeak) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    CastTraitsImplUnion::<Union<T, ByteArray>>::allow_from_heap_object_weak_tagged::<U, V>(value)
}

#[inline]
pub unsafe fn is_union_2<U: Copy, T: Copy, V: Copy, W: Copy, X: Copy>(value: Tagged<U>) -> bool
where
    W: heap_layout::AllowFrom<TaggedHeapObject, X>,
{
    CastTraitsImplUnion::<Union<T, Weak<V>>>::allow_from_tagged_2::<U, W, X>(value)
}

#[inline]
pub unsafe fn is_union_cleared_weak_value_2<T: Copy, U: Copy>(value: TaggedClearedWeakValue) -> bool {
    CastTraitsImplUnion::<Union<T, Weak<U>>>::allow_from_cleared_weak_value_2(value)
}

#[inline]
pub unsafe fn is_union_read_only_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
) -> bool
where
    W: heap_layout::AllowFrom<TaggedHeapObject, X>,
{
    CastTraitsImplUnion::<Union<U, Weak<V>>>::allow_from_read_only_tagged_2::<T, W, X>(value)
}

#[inline]
pub unsafe fn is_union_heap_object_read_only_2<T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedHeapObjectReadOnly,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
{
    CastTraitsImplUnion::<Union<T, Weak<U>>>::allow_from_heap_object_read_only_tagged_2::<V, W>(value)
}

#[inline]
pub unsafe fn is_union_smi_2<T: Copy, U: Copy, V: Copy, W: Copy>(value: TaggedSmi) -> bool
where
    V: heap_layout::AllowFrom<TaggedObject, W>,
{
    CastTraitsImplUnion::<Union<T, Weak<U>>>::allow_from_smi_tagged_2::<V, W>(value)
}

#[inline]
pub unsafe fn is_union_union_union_tagged_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
    value: TaggedUnion<Union<T, U>, V>,
) -> bool
where
    Y: heap_layout::AllowFrom<V, Z>,
{
    CastTraitsImplUnion::<Union<W, Weak<X>>>::allow_from_union_tagged_3::<T, U, V, Y, Z>(value)
}

#[inline]
pub unsafe fn is_union_union_union_tagged_4<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    X: heap_layout::AllowFrom<TaggedHeapObject, Y>,
    T2: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplUnion::<Union<V, Weak<W>>>::allow_from_union_tagged_4::<T, U, X, Y, Z, T2>(value)
}

#[inline]
pub unsafe fn is_union_fixed_array_union_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedFixedArrayUnionFixedArray,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplUnion::<Union<T, Weak<U>>>::allow_from_fixed_array_union_tagged_2::<V, W, X>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_union_union_tagged_3<U: Copy, T: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    W: heap_layout::AllowFrom<X, Y>,
    X: New<usize>,
    Z: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplUnion::<Union<T, Weak<V>>>::allow_from_tagged_union_2::<U, W, X, Y, Z>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_union_smi_union<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedSmiUnionFixedArrayWeak,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedObject, W>,
    X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplUnion::<Union<T, Weak<U>>>::allow_from_smi_union_tagged::<V, W, X>(value)
}

#[inline]
pub unsafe fn is_union_fixed_array_weak_union<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedFixedArrayWeakUnionByteArrayWeak,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplUnion::<Union<T, Weak<U>>>::allow_from_fixed_array_weak_union_tagged::<V, W, X>(value)
}

#[inline]
pub unsafe fn is_union_weak_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(value: TaggedWeak<Weak<T>>) -> bool
where
    W: heap_layout::AllowFrom<TaggedHeapObject, X>,
    Y: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplUnion::<Union<U, Weak<V>>>::allow_from_weak_tagged_2::<T, W, X, Y>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_union_heap_object_weak_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedHeapObjectWeak,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplUnion::<Union<T, Weak<U>>>::allow_from_heap_object_weak_tagged_2::<V, W, X>(value)
}

#[inline]
pub unsafe fn is_union_union_union_tagged_5<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    W: heap_layout::AllowFrom<X, Y>,
    TaggedUnion<Union<Z, T2>, X>: New<usize>,
{
    CastTraitsImplUnion::<Union<Smi, V>>::allow_from_union_tagged_5::<T, U, W, X, Y, Z, T2>(value)
}

#[inline]
pub unsafe fn is_union_fixed_array_union_3<T: Copy, U: Copy, V: Copy>(value: TaggedFixedArrayUnionFixedArray) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    CastTraitsImplUnion::<Union<Smi, T>>::allow_from_fixed_array_union_tagged_3::<U, V>(value)
}

#[inline]
pub unsafe fn is_union_union_tagged_4<U: Copy, T: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    V: heap_layout::AllowFrom<W, X>,
    W: New<usize>,
{
    CastTraitsImplUnion::<Union<Smi, T>>::allow_from_tagged_union_3::<U, V, W, X>(value)
}

#[inline]
pub unsafe fn is_union_weak_3<T: Copy, U: Copy, V: Copy, W: Copy>(value: TaggedWeak<Weak<T>>) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
{
    CastTraitsImplUnion::<Union<Smi, U>>::allow_from_weak_tagged_3::<T, V, W>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_union_heap_object_weak_3<T: Copy, U: Copy, V: Copy>(value: TaggedHeapObjectWeak) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    CastTraitsImplUnion::<Union<Smi, T>>::allow_from_heap_object_weak_tagged_3::<U, V>(value)
}

#[inline]
pub unsafe fn is_js_any<T: Copy, U: Copy>(value: T) -> bool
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
    CastTraitsImplUnion::<UnionHeapNumberBigInt>::allow_from_tagged_4::<T, U>(value)
}

#[inline]
pub unsafe fn is_js_any_union_union_tagged<T: Copy, U: Copy, V: Copy>(value: TaggedUnion<Union<T, U>, V>) -> bool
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
    CastTraitsImplUnion::<UnionHeapNumberBigInt>::allow_from_union_tagged_6::<T, U, V>(value)
}

#[inline]
pub unsafe fn is_js_any_union_tagged<U: Copy, T: Copy>(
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
    CastTraitsImplUnion::<UnionHeapNumberBigInt>::allow_from_tagged_union_4::<U, T>(value)
}

#[inline]
pub unsafe fn is_js_primitive<T: Copy, U: Copy>(value: T) -> bool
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
    CastTraitsImplUnion::<UnionHeapNumberBigInt_2>::allow_from_tagged_4::<T, U>(value)
}

#[inline]
pub unsafe fn is_js_primitive_union_union_tagged<T: Copy, U: Copy, V: Copy>(value: TaggedUnion<Union<T, U>, V>) -> bool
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
    CastTraitsImplUnion::<UnionHeapNumberBigInt_2>::allow_from_union_tagged_6::<T, U, V>(value)
}

#[inline]
pub unsafe fn is_js_primitive_union_tagged<U: Copy, T: Copy>(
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
    CastTraitsImplUnion::<UnionHeapNumberBigInt_2>::allow_from_tagged_union_4::<U, T>(value)
}

#[inline]
pub unsafe fn is_maybe_object<T: Copy, U: Copy>(value: T) -> bool
where
    CastTraitsSmi: heap_layout::AllowFrom<T, ()>,
    CastTraitsHeapObject: heap_layout::AllowFrom<T, ()>,
{
    CastTraitsImplUnion::<UnionHeapObject>::allow_from_tagged_4::<T, U>(value)
}

#[inline]
pub unsafe fn is_maybe_object_union_union_tagged<T: Copy, U: Copy, V: Copy>(value: TaggedUnion<Union<T, U>, V>) -> bool
where
    CastTraitsSmi: heap_layout::AllowFrom<V, ()>,
    CastTraitsHeapObject: heap_layout::AllowFrom<V, ()>,
{
    CastTraitsImplUnion::<UnionHeapObject>::allow_from_union_tagged_6::<T, U, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_maybe_object_union_tagged<U: Copy, T: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    CastTraitsHeapObject: heap_layout::AllowFrom<T, ()>,
    T: New<usize>,
{
    CastTraitsImplUnion::<UnionHeapObject>::allow_from_tagged_union_4::<U, T>(value)
}

#[inline]
pub unsafe fn is_smi_union_union_tagged<T: Copy, U: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    CastTraitsImplUnion::<UnionFixedArrayWeakSmi>::allow_from_union_tagged_6::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_smi_union_tagged<U: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    CastTraitsImplUnion::<UnionFixedArrayWeakSmi>::allow_from_tagged_union_4::<U>(value)
}

#[inline]
pub unsafe fn is_smi_union_weak_tagged<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
    CastTraitsImplUnion::<UnionFixedArrayWeakSmi>::allow_from_weak_tagged_4::<T>(value)
}

#[inline]
pub unsafe fn is_fixed_array_2<U: Copy>(value: Tagged<U>) -> bool {
    CastTraitsImplUnion::<UnionByteArrayFixedArrayWeak>::allow_from_tagged_3::<U>(value)
}

#[inline]
pub unsafe fn is_fixed_array_read_only<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
    CastTraitsImplUnion::<UnionByteArrayFixedArrayWeak>::allow_from_read_only_tagged_3::<T>(value)
}

#[inline]
pub unsafe fn is_fixed_array_union_union_tagged<T: Copy, U: Copy, V: Copy>(value: TaggedUnion<Union<T, U>, V>) -> bool
where
    CastTraitsByteArray: heap_layout::AllowFrom<V, ()>,
{
    CastTraitsImplUnion::<UnionByteArrayFixedArrayWeak>::allow_from_union_tagged_6::<T, U, V>(value)
}

#[inline]
pub unsafe fn is_fixed_array_union_union_tagged_2<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    CastTraitsImplUnion::<UnionByteArrayFixedArrayWeak>::allow_from_union_tagged_7::<T, U, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_fixed_array_union_tagged<U: Copy, T: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    CastTraitsByteArray: heap_layout::AllowFrom<T, ()>,
    T: New<usize>,
{
    CastTraitsImplUnion::<UnionByteArrayFixedArrayWeak>::allow_from_tagged_union_4::<U, T>(value)
}

#[inline]
pub unsafe fn is_fixed_array_weak<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
    CastTraitsImplUnion::<UnionByteArrayFixedArrayWeak>::allow_from_weak_tagged_4::<T>(value)
}

#[inline]
pub unsafe fn is_fixed_array_union_union_tagged_3<T: Copy, U: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    CastTraitsImplUnion::<UnionByteArrayWeakFixedArrayWeak>::allow_from_union_tagged_6::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_fixed_array_union_tagged_2<U: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    CastTraitsImplUnion::<UnionByteArrayWeakFixedArrayWeak>::allow_from_tagged_union_4::<U>(value)
}

#[inline]
pub unsafe fn is_fixed_array_weak_2<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
    CastTraitsImplUnion::<UnionByteArrayWeakFixedArrayWeak>::allow_from_weak_tagged_4::<T>(value)
}

#[inline]
pub unsafe fn is_weak_union_tagged<T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    W: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplWeak::<Weak<V>>::allow_from_union_union_tagged::<T, U, W>(value)
}

#[inline]
pub unsafe fn is_weak_fixed_array_union_tagged<T: Copy, U: Copy>(value: TaggedFixedArrayUnionFixedArray) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplWeak::<Weak<T>>::allow_from_fixed_array_union::<U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_weak_tagged<U: Copy, T: Copy, V: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplWeak::<Weak<T>>::allow_from_union_tagged::<U, V>(value)
}

#[inline]
pub unsafe fn is_weak_fixed_array_weak_union_tagged<T: Copy, U: Copy>(
    value: TaggedFixedArrayWeakUnionByteArrayWeak,
) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplWeak::<Weak<T>>::allow_from_fixed_array_weak_union::<U>(value)
}

#[inline]
pub unsafe fn is_weak_weak_tagged<T: Copy, U: Copy, V: Copy>(value: TaggedWeak<Weak<T>>) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplWeak::<Weak<U>>::allow_from_weak::<T, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_weak_heap_object<T: Copy, U: Copy>(value: TaggedHeapObjectWeak) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplWeak::<Weak<T>>::allow_from_heap_object::<U>(value)
}

impl Is<AccessorPair, Object, (), (), (), (), (), (), false> for TaggedObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedObject,
            CastTraitsImpl<AccessorPair>,
            Object,
            CastTraitsAccessorPair,
            (),
            false,
            (),
            CastTraitsAccessorPair,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<AllocationSite, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<AllocationSite>,
            HeapObject,
            CastTraitsAllocationSite,
            (),
            false,
            (),
            CastTraitsAllocationSite,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<ArrayBoilerplateDescription, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<ArrayBoilerplateDescription>,
            HeapObject,
            CastTraitsArrayBoilerplateDescription,
            (),
            false,
            (),
            CastTraitsArrayBoilerplateDescription,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<BigInt, T, (), (), (), (), (), (), false> for U
where
    CastTraitsBigInt: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<U, CastTraitsImpl<BigInt>, T, CastTraitsBigInt, (), false, (), CastTraitsBigInt, (), false, (), (), (), ()>(
            value,
        )
    }
}

impl<T: Copy, U: Copy> Is<Boolean, T, (), (), (), (), (), (), false> for U
where
    CastTraitsBoolean: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            CastTraitsImpl<Boolean>,
            T,
            CastTraitsBoolean,
            (),
            false,
            (),
            CastTraitsBoolean,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<ByteArray, T, (), (), (), (), (), (), false> for U
where
    CastTraitsByteArray: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            CastTraitsImpl<ByteArray>,
            T,
            CastTraitsByteArray,
            (),
            false,
            (),
            CastTraitsByteArray,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<BytecodeArray, T, (), (), (), (), (), (), false> for U
where
    CastTraitsBytecodeArray: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            CastTraitsImpl<BytecodeArray>,
            T,
            CastTraitsBytecodeArray,
            (),
            false,
            (),
            CastTraitsBytecodeArray,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<ClearedWeakValue, T, (), (), (), (), (), (), false> for U
where
    CastTraitsImplClearedWeakValue: AllowFrom<Self, T, (), (), false, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<U, CastTraitsImplClearedWeakValue, T, (), (), false, (), (), (), false, (), (), (), ()>(value)
    }
}

impl<T: Copy, U: Copy> Is<Code, T, (), (), (), (), (), (), false> for U
where
    CastTraitsCode: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<U, CastTraitsImpl<Code>, T, CastTraitsCode, (), false, (), CastTraitsCode, (), false, (), (), (), ()>(
            value,
        )
    }
}

impl Is<ContextCell, Object, (), (), (), (), (), (), false> for TaggedObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedObject,
            CastTraitsImpl<ContextCell>,
            Object,
            CastTraitsContextCell,
            (),
            false,
            (),
            CastTraitsContextCell,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<CppGCManaged<NativeModule>, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<CppGCManaged<NativeModule>>,
            HeapObject,
            CastTraitsCppGCManagedBase,
            (),
            false,
            (),
            CastTraitsCppGCManagedBase,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<DataHandler, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<DataHandler>,
            HeapObject,
            CastTraitsDataHandler,
            (),
            false,
            (),
            CastTraitsDataHandler,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<ExtendedMap, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<ExtendedMap>,
            HeapObject,
            CastTraitsExtendedMap,
            (),
            false,
            (),
            CastTraitsExtendedMap,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<ExternalOneByteString, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<ExternalOneByteString>,
            HeapObject,
            CastTraitsExternalOneByteString,
            (),
            false,
            (),
            CastTraitsExternalOneByteString,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<False, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<False>,
            HeapObject,
            CastTraitsFalse,
            (),
            false,
            (),
            CastTraitsFalse,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<FixedArray, T, (), (), (), (), (), (), false> for U
where
    CastTraitsFixedArray: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            CastTraitsImpl<FixedArray>,
            T,
            CastTraitsFixedArray,
            (),
            false,
            (),
            CastTraitsFixedArray,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<FreeSpace, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<FreeSpace>,
            HeapObject,
            CastTraitsFreeSpace,
            (),
            false,
            (),
            CastTraitsFreeSpace,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<HeapNumber, T, (), (), (), (), (), (), false> for U
where
    CastTraitsHeapNumber: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            CastTraitsImpl<HeapNumber>,
            T,
            CastTraitsHeapNumber,
            (),
            false,
            (),
            CastTraitsHeapNumber,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<HeapObject, T, (), (), (), (), (), (), false> for U
where
    CastTraitsHeapObject: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            CastTraitsImpl<HeapObject>,
            T,
            CastTraitsHeapObject,
            (),
            false,
            (),
            CastTraitsHeapObject,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<Hole, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<Hole>,
            HeapObject,
            CastTraitsHole,
            (),
            false,
            (),
            CastTraitsHole,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<InstructionStream, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<InstructionStream>,
            HeapObject,
            CastTraitsInstructionStream,
            (),
            false,
            (),
            CastTraitsInstructionStream,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<InternalizedString, T, (), (), (), (), (), (), false> for U
where
    CastTraitsInternalizedString: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            CastTraitsImpl<InternalizedString>,
            T,
            CastTraitsInternalizedString,
            (),
            false,
            (),
            CastTraitsInternalizedString,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<InterpreterData, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<InterpreterData>,
            HeapObject,
            CastTraitsInterpreterData,
            (),
            false,
            (),
            CastTraitsInterpreterData,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<JSArgumentsObject, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<JSArgumentsObject>,
            HeapObject,
            CastTraitsJSArgumentsObject,
            (),
            false,
            (),
            CastTraitsJSArgumentsObject,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<JSArray, T, (), (), (), (), (), (), false> for U
where
    CastTraitsJSArray: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            CastTraitsImpl<JSArray>,
            T,
            CastTraitsJSArray,
            (),
            false,
            (),
            CastTraitsJSArray,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<JSArrayBuffer, T, (), (), (), (), (), (), false> for U
where
    CastTraitsJSArrayBuffer: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            CastTraitsImpl<JSArrayBuffer>,
            T,
            CastTraitsJSArrayBuffer,
            (),
            false,
            (),
            CastTraitsJSArrayBuffer,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<JSArrayIterator, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<JSArrayIterator>,
            HeapObject,
            CastTraitsJSArrayIterator,
            (),
            false,
            (),
            CastTraitsJSArrayIterator,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<JSBoundFunction, Object, (), (), (), (), (), (), false> for TaggedObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedObject,
            CastTraitsImpl<JSBoundFunction>,
            Object,
            CastTraitsJSBoundFunction,
            (),
            false,
            (),
            CastTraitsJSBoundFunction,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<JSDate, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<JSDate>,
            HeapObject,
            CastTraitsJSDate,
            (),
            false,
            (),
            CastTraitsJSDate,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<JSFunction, T, (), (), (), (), (), (), false> for U
where
    CastTraitsJSFunction: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            CastTraitsImpl<JSFunction>,
            T,
            CastTraitsJSFunction,
            (),
            false,
            (),
            CastTraitsJSFunction,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<JSFunctionOrBoundFunctionOrWrappedFunction, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<JSFunctionOrBoundFunctionOrWrappedFunction>,
            HeapObject,
            CastTraitsJSFunctionOrBoundFunctionOrWrappedFunction,
            (),
            false,
            (),
            CastTraitsJSFunctionOrBoundFunctionOrWrappedFunction,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<JSGeneratorObject, T, (), (), (), (), (), (), false> for U
where
    CastTraitsJSGeneratorObject: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            CastTraitsImpl<JSGeneratorObject>,
            T,
            CastTraitsJSGeneratorObject,
            (),
            false,
            (),
            CastTraitsJSGeneratorObject,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<JSGlobalObject, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<JSGlobalObject>,
            HeapObject,
            CastTraitsJSGlobalObject,
            (),
            false,
            (),
            CastTraitsJSGlobalObject,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<JSGlobalProxy, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<JSGlobalProxy>,
            HeapObject,
            CastTraitsJSGlobalProxy,
            (),
            false,
            (),
            CastTraitsJSGlobalProxy,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<JSMap, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<JSMap>,
            HeapObject,
            CastTraitsJSMap,
            (),
            false,
            (),
            CastTraitsJSMap,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<JSMapIterator, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<JSMapIterator>,
            HeapObject,
            CastTraitsJSMapIterator,
            (),
            false,
            (),
            CastTraitsJSMapIterator,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<JSObject, T, (), (), (), (), (), (), false> for U
where
    CastTraitsJSObject: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            CastTraitsImpl<JSObject>,
            T,
            CastTraitsJSObject,
            (),
            false,
            (),
            CastTraitsJSObject,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<JSPrimitiveWrapper, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<JSPrimitiveWrapper>,
            HeapObject,
            CastTraitsJSPrimitiveWrapper,
            (),
            false,
            (),
            CastTraitsJSPrimitiveWrapper,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<JSPromise, Object, (), (), (), (), (), (), false> for TaggedObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedObject,
            CastTraitsImpl<JSPromise>,
            Object,
            CastTraitsJSPromise,
            (),
            false,
            (),
            CastTraitsJSPromise,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<JSProxy, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<JSProxy>,
            HeapObject,
            CastTraitsJSProxy,
            (),
            false,
            (),
            CastTraitsJSProxy,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<JSReceiver, T, (), (), (), (), (), (), false> for U
where
    CastTraitsJSReceiver: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            CastTraitsImpl<JSReceiver>,
            T,
            CastTraitsJSReceiver,
            (),
            false,
            (),
            CastTraitsJSReceiver,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<JSRegExp, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<JSRegExp>,
            HeapObject,
            CastTraitsJSRegExp,
            (),
            false,
            (),
            CastTraitsJSRegExp,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<JSSet, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<JSSet>,
            HeapObject,
            CastTraitsJSSet,
            (),
            false,
            (),
            CastTraitsJSSet,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<JSSetIterator, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<JSSetIterator>,
            HeapObject,
            CastTraitsJSSetIterator,
            (),
            false,
            (),
            CastTraitsJSSetIterator,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<JSTypedArray, T, (), (), (), (), (), (), false> for U
where
    CastTraitsJSTypedArray: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            CastTraitsImpl<JSTypedArray>,
            T,
            CastTraitsJSTypedArray,
            (),
            false,
            (),
            CastTraitsJSTypedArray,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<JSWeakMap, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<JSWeakMap>,
            HeapObject,
            CastTraitsJSWeakMap,
            (),
            false,
            (),
            CastTraitsJSWeakMap,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<JSWeakSet, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<JSWeakSet>,
            HeapObject,
            CastTraitsJSWeakSet,
            (),
            false,
            (),
            CastTraitsJSWeakSet,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<JSWrappedFunction, Object, (), (), (), (), (), (), false> for TaggedObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedObject,
            CastTraitsImpl<JSWrappedFunction>,
            Object,
            CastTraitsJSWrappedFunction,
            (),
            false,
            (),
            CastTraitsJSWrappedFunction,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<Map, T, (), (), (), (), (), (), false> for U
where
    CastTraitsMap: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<U, CastTraitsImpl<Map>, T, CastTraitsMap, (), false, (), CastTraitsMap, (), false, (), (), (), ()>(value)
    }
}

impl Is<Module, Object, (), (), (), (), (), (), false> for TaggedObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedObject,
            CastTraitsImpl<Module>,
            Object,
            CastTraitsModule,
            (),
            false,
            (),
            CastTraitsModule,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<Name, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<Name>,
            HeapObject,
            CastTraitsName,
            (),
            false,
            (),
            CastTraitsName,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<NativeContext, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<NativeContext>,
            HeapObject,
            CastTraitsNativeContext,
            (),
            false,
            (),
            CastTraitsNativeContext,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<Null, T, (), (), (), (), (), (), false> for U
where
    CastTraitsNull: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<U, CastTraitsImpl<Null>, T, CastTraitsNull, (), false, (), CastTraitsNull, (), false, (), (), (), ()>(
            value,
        )
    }
}

impl Is<Object, Object, (), (), (), (), (), (), false> for TaggedObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedObject,
            CastTraitsImpl<Object>,
            Object,
            CastTraitsObject,
            (),
            false,
            (),
            CastTraitsObject,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<ObjectBoilerplateDescription, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<ObjectBoilerplateDescription>,
            HeapObject,
            CastTraitsObjectBoilerplateDescription,
            (),
            false,
            (),
            CastTraitsObjectBoilerplateDescription,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<Oddball, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<Oddball>,
            HeapObject,
            CastTraitsOddball,
            (),
            false,
            (),
            CastTraitsOddball,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<OptimizedOut, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<OptimizedOut>,
            HeapObject,
            CastTraitsOptimizedOut,
            (),
            false,
            (),
            CastTraitsOptimizedOut,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<PrototypeSharedClosureInfo, Object, (), (), (), (), (), (), false> for TaggedObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedObject,
            CastTraitsImpl<PrototypeSharedClosureInfo>,
            Object,
            CastTraitsPrototypeSharedClosureInfo,
            (),
            false,
            (),
            CastTraitsPrototypeSharedClosureInfo,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> Is<ReadOnly<T>, U, W, (), (), (), (), (), false> for V
where
    CastTraits<ReadOnly<T>>: heap_layout::AllowFrom<Self, W>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            V,
            CastTraitsImpl<ReadOnly<T>>,
            U,
            CastTraits<ReadOnly<T>>,
            W,
            false,
            (),
            CastTraits<ReadOnly<T>>,
            W,
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<RegExpData, T, (), (), (), (), (), (), false> for U
where
    CastTraitsRegExpData: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            CastTraitsImpl<RegExpData>,
            T,
            CastTraitsRegExpData,
            (),
            false,
            (),
            CastTraitsRegExpData,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<RegExpDataWrapper, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<RegExpDataWrapper>,
            HeapObject,
            CastTraitsRegExpDataWrapper,
            (),
            false,
            (),
            CastTraitsRegExpDataWrapper,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<ScopeInfo, T, (), (), (), (), (), (), false> for U
where
    CastTraitsScopeInfo: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            CastTraitsImpl<ScopeInfo>,
            T,
            CastTraitsScopeInfo,
            (),
            false,
            (),
            CastTraitsScopeInfo,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<Script, T, (), (), (), (), (), (), false> for U
where
    CastTraitsScript: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<U, CastTraitsImpl<Script>, T, CastTraitsScript, (), false, (), CastTraitsScript, (), false, (), (), (), ()>(
            value,
        )
    }
}

impl Is<SeqOneByteString, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<SeqOneByteString>,
            HeapObject,
            CastTraitsSeqOneByteString,
            (),
            false,
            (),
            CastTraitsSeqOneByteString,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<SharedFunctionInfo, T, (), (), (), (), (), (), false> for U
where
    CastTraitsSharedFunctionInfo: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            CastTraitsImpl<SharedFunctionInfo>,
            T,
            CastTraitsSharedFunctionInfo,
            (),
            false,
            (),
            CastTraitsSharedFunctionInfo,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<SlicedString, Object, (), (), (), (), (), (), false> for TaggedObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedObject,
            CastTraitsImpl<SlicedString>,
            Object,
            CastTraitsSlicedString,
            (),
            false,
            (),
            CastTraitsSlicedString,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<Smi, T, (), (), (), (), (), (), false> for U
where
    CastTraitsSmi: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<U, CastTraitsImpl<Smi>, T, CastTraitsSmi, (), false, (), CastTraitsSmi, (), false, (), (), (), ()>(value)
    }
}

impl Is<SourceTextModule, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<SourceTextModule>,
            HeapObject,
            CastTraitsSourceTextModule,
            (),
            false,
            (),
            CastTraitsSourceTextModule,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<String, T, (), (), (), (), (), (), false> for U
where
    CastTraitsString: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<U, CastTraitsImpl<String>, T, CastTraitsString, (), false, (), CastTraitsString, (), false, (), (), (), ()>(
            value,
        )
    }
}

impl<T: Copy, U: Copy> Is<Symbol, T, (), (), (), (), (), (), false> for U
where
    CastTraitsSymbol: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<U, CastTraitsImpl<Symbol>, T, CastTraitsSymbol, (), false, (), CastTraitsSymbol, (), false, (), (), (), ()>(
            value,
        )
    }
}

impl Is<TemplateInfo, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<TemplateInfo>,
            HeapObject,
            CastTraitsTemplateInfo,
            (),
            false,
            (),
            CastTraitsTemplateInfo,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<TheHole, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<TheHole>,
            HeapObject,
            CastTraitsTheHole,
            (),
            false,
            (),
            CastTraitsTheHole,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<ThinString, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<ThinString>,
            HeapObject,
            CastTraitsThinString,
            (),
            false,
            (),
            CastTraitsThinString,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<True, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<True>,
            HeapObject,
            CastTraitsTrue,
            (),
            false,
            (),
            CastTraitsTrue,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<TrustedByteArray, T, (), (), (), (), (), (), false> for U
where
    CastTraitsTrustedByteArray: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            CastTraitsImpl<TrustedByteArray>,
            T,
            CastTraitsTrustedByteArray,
            (),
            false,
            (),
            CastTraitsTrustedByteArray,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<TrustedFixedArray, Object, (), (), (), (), (), (), false> for TaggedObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedObject,
            CastTraitsImpl<TrustedFixedArray>,
            Object,
            CastTraitsTrustedFixedArray,
            (),
            false,
            (),
            CastTraitsTrustedFixedArray,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<Tuple2, T, (), (), (), (), (), (), false> for U
where
    CastTraitsTuple2: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<U, CastTraitsImpl<Tuple2>, T, CastTraitsTuple2, (), false, (), CastTraitsTuple2, (), false, (), (), (), ()>(
            value,
        )
    }
}

impl<T: Copy, U: Copy> Is<Undefined, T, (), (), (), (), (), (), false> for U
where
    CastTraitsUndefined: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            CastTraitsImpl<Undefined>,
            T,
            CastTraitsUndefined,
            (),
            false,
            (),
            CastTraitsUndefined,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<UnionInterpreterData, Union<Smi, TrustedObject>, (), (), (), (), (), (), false>
    for TaggedSmiUnionTrustedObject
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedSmiUnionTrustedObject,
            CastTraitsImplUnion<UnionInterpreterData>,
            Union<Smi, TrustedObject>,
            (),
            (),
            false,
            (),
            (),
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    Is<Union<T, U>, Object, V, W, X, Y, Z, T2, false> for TaggedObject
where
    V: AllowFrom<Self, Object, W, X, false, (), (), (), ()>,
    Y: AllowFrom<Self, Object, Z, T2, false, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<TaggedObject, CastTraitsImplUnion<Union<T, U>>, Object, (), (), false, (), V, W, false, X, Y, Z, T2>(value)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    Is<Union<T, U>, HeapObject, V, W, X, Y, Z, T2, false> for TaggedHeapObject
where
    V: AllowFrom<Self, HeapObject, W, X, false, (), (), (), ()>,
    Y: AllowFrom<Self, HeapObject, Z, T2, false, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<TaggedHeapObject, CastTraitsImplUnion<Union<T, U>>, HeapObject, (), (), false, (), V, W, false, X, Y, Z, T2>(
            value,
        )
    }
}

impl<T: Copy> Is<UnionHeapNumberBigInt, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<Tagged<T>, CastTraitsImplUnion<UnionHeapNumberBigInt>, T, (), (), false, (), (), (), false, (), (), (), ()>(
            value,
        )
    }
}

#[cfg(feature = "unittests")]
impl Is<UnionHeapNumberBigInt, ClearedWeakValue, (), (), (), (), (), (), false> for TaggedClearedWeakValue {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedClearedWeakValue,
            CastTraitsImplUnion<UnionHeapNumberBigInt>,
            ClearedWeakValue,
            (),
            (),
            false,
            (),
            (),
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<UnionHeapNumberBigInt, ReadOnly<T>, (), (), (), (), (), (), false>
    for TaggedReadOnly<ReadOnly<T>, U>
where
    CastTraitsImplUnion<UnionHeapNumberBigInt>: AllowFrom<Self, ReadOnly<T>, (), (), false, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedReadOnly<ReadOnly<T>, U>,
            CastTraitsImplUnion<UnionHeapNumberBigInt>,
            ReadOnly<T>,
            (),
            (),
            false,
            (),
            (),
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

#[cfg(feature = "unittests")]
impl Is<UnionHeapNumberBigInt, Smi, (), (), (), (), (), (), false> for TaggedSmi {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<TaggedSmi, CastTraitsImplUnion<UnionHeapNumberBigInt>, Smi, (), (), false, (), (), (), false, (), (), (), ()>(
            value,
        )
    }
}

impl Is<UnionHeapNumberBigInt, UnionByteArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedFixedArrayUnionByteArrayWeak,
            CastTraitsImplUnion<UnionHeapNumberBigInt>,
            UnionByteArrayWeakFixedArray,
            TaggedHeapObject,
            FixedArray,
            false,
            ByteArray,
            TaggedHeapObject,
            FixedArray,
            false,
            ByteArray,
            (),
            (),
            (),
        >(value)
    }
}

impl Is<UnionHeapNumberBigInt, UnionByteArrayWeakFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedFixedArrayReadOnlyUnion
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedFixedArrayReadOnlyUnion,
            CastTraitsImplUnion<UnionHeapNumberBigInt>,
            UnionByteArrayWeakFixedArrayReadOnly,
            TaggedHeapObject,
            ReadOnly<FixedArray>,
            false,
            ByteArray,
            TaggedHeapObject,
            ReadOnly<FixedArray>,
            false,
            ByteArray,
            (),
            (),
            (),
        >(value)
    }
}

impl Is<UnionHeapNumberBigInt, UnionFixedArrayWeakSmi, (), (), (), (), (), (), false> for TaggedSmiUnionFixedArrayWeak {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedSmiUnionFixedArrayWeak,
            CastTraitsImplUnion<UnionHeapNumberBigInt>,
            UnionFixedArrayWeakSmi,
            TaggedObject,
            Smi,
            false,
            FixedArray,
            TaggedObject,
            Smi,
            false,
            FixedArray,
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy> Is<UnionHeapNumberBigInt, Union<Weak<FixedArray>, T>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            CastTraitsImplUnion<UnionHeapNumberBigInt>,
            Union<Weak<FixedArray>, T>,
            TaggedHeapObject,
            FixedArray,
            false,
            ByteArray,
            TaggedHeapObject,
            FixedArray,
            false,
            ByteArray,
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy> Is<UnionHeapNumberBigInt, Weak<T>, (), (), (), (), (), (), false> for TaggedWeak<Weak<T>> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedWeak<Weak<T>>,
            CastTraitsImplUnion<UnionHeapNumberBigInt>,
            Weak<T>,
            (),
            (),
            false,
            (),
            (),
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

#[cfg(feature = "unittests")]
impl Is<UnionHeapNumberBigInt, Weak<HeapObject>, (), (), (), (), (), (), false> for TaggedHeapObjectWeak {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObjectWeak,
            CastTraitsImplUnion<UnionHeapNumberBigInt>,
            Weak<HeapObject>,
            (),
            (),
            false,
            (),
            (),
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy> Is<UnionHeapNumberBigInt_2, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<Tagged<T>, CastTraitsImplUnion<UnionHeapNumberBigInt_2>, T, (), (), false, (), (), (), false, (), (), (), ()>(
            value,
        )
    }
}

#[cfg(feature = "unittests")]
impl Is<UnionHeapNumberBigInt_2, ClearedWeakValue, (), (), (), (), (), (), false> for TaggedClearedWeakValue {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedClearedWeakValue,
            CastTraitsImplUnion<UnionHeapNumberBigInt_2>,
            ClearedWeakValue,
            (),
            (),
            false,
            (),
            (),
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<UnionHeapNumberBigInt_2, ReadOnly<T>, (), (), (), (), (), (), false>
    for TaggedReadOnly<ReadOnly<T>, U>
where
    CastTraitsImplUnion<UnionHeapNumberBigInt_2>: AllowFrom<Self, ReadOnly<T>, (), (), false, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedReadOnly<ReadOnly<T>, U>,
            CastTraitsImplUnion<UnionHeapNumberBigInt_2>,
            ReadOnly<T>,
            (),
            (),
            false,
            (),
            (),
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

#[cfg(feature = "unittests")]
impl Is<UnionHeapNumberBigInt_2, Smi, (), (), (), (), (), (), false> for TaggedSmi {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedSmi,
            CastTraitsImplUnion<UnionHeapNumberBigInt_2>,
            Smi,
            (),
            (),
            false,
            (),
            (),
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<UnionHeapNumberBigInt_2, UnionByteArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedFixedArrayUnionByteArrayWeak,
            CastTraitsImplUnion<UnionHeapNumberBigInt_2>,
            UnionByteArrayWeakFixedArray,
            TaggedHeapObject,
            FixedArray,
            false,
            ByteArray,
            TaggedHeapObject,
            FixedArray,
            false,
            ByteArray,
            (),
            (),
            (),
        >(value)
    }
}

impl Is<UnionHeapNumberBigInt_2, UnionByteArrayWeakFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedFixedArrayReadOnlyUnion
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedFixedArrayReadOnlyUnion,
            CastTraitsImplUnion<UnionHeapNumberBigInt_2>,
            UnionByteArrayWeakFixedArrayReadOnly,
            TaggedHeapObject,
            ReadOnly<FixedArray>,
            false,
            ByteArray,
            TaggedHeapObject,
            ReadOnly<FixedArray>,
            false,
            ByteArray,
            (),
            (),
            (),
        >(value)
    }
}

impl Is<UnionHeapNumberBigInt_2, UnionFixedArrayWeakSmi, (), (), (), (), (), (), false>
    for TaggedSmiUnionFixedArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedSmiUnionFixedArrayWeak,
            CastTraitsImplUnion<UnionHeapNumberBigInt_2>,
            UnionFixedArrayWeakSmi,
            TaggedObject,
            Smi,
            false,
            FixedArray,
            TaggedObject,
            Smi,
            false,
            FixedArray,
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy> Is<UnionHeapNumberBigInt_2, Union<Weak<FixedArray>, T>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            CastTraitsImplUnion<UnionHeapNumberBigInt_2>,
            Union<Weak<FixedArray>, T>,
            TaggedHeapObject,
            FixedArray,
            false,
            ByteArray,
            TaggedHeapObject,
            FixedArray,
            false,
            ByteArray,
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy> Is<UnionHeapNumberBigInt_2, Weak<T>, (), (), (), (), (), (), false> for TaggedWeak<Weak<T>> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedWeak<Weak<T>>,
            CastTraitsImplUnion<UnionHeapNumberBigInt_2>,
            Weak<T>,
            (),
            (),
            false,
            (),
            (),
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

#[cfg(feature = "unittests")]
impl Is<UnionHeapNumberBigInt_2, Weak<HeapObject>, (), (), (), (), (), (), false> for TaggedHeapObjectWeak {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObjectWeak,
            CastTraitsImplUnion<UnionHeapNumberBigInt_2>,
            Weak<HeapObject>,
            (),
            (),
            false,
            (),
            (),
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy> Is<UnionHeapObject, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<Tagged<T>, CastTraitsImplUnion<UnionHeapObject>, T, (), (), false, (), (), (), false, (), (), (), ()>(
            value,
        )
    }
}

#[cfg(feature = "unittests")]
impl Is<UnionHeapObject, ClearedWeakValue, (), (), (), (), (), (), false> for TaggedClearedWeakValue {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedClearedWeakValue,
            CastTraitsImplUnion<UnionHeapObject>,
            ClearedWeakValue,
            (),
            (),
            false,
            (),
            (),
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<UnionHeapObject, ReadOnly<T>, (), (), (), (), (), (), false>
    for TaggedReadOnly<ReadOnly<T>, U>
where
    CastTraitsImplUnion<UnionHeapObject>: AllowFrom<Self, ReadOnly<T>, (), (), false, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedReadOnly<ReadOnly<T>, U>,
            CastTraitsImplUnion<UnionHeapObject>,
            ReadOnly<T>,
            (),
            (),
            false,
            (),
            (),
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

#[cfg(feature = "unittests")]
impl Is<UnionHeapObject, Smi, (), (), (), (), (), (), false> for TaggedSmi {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<TaggedSmi, CastTraitsImplUnion<UnionHeapObject>, Smi, (), (), false, (), (), (), false, (), (), (), ()>(
            value,
        )
    }
}

impl Is<UnionHeapObject, UnionByteArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedFixedArrayUnionByteArrayWeak,
            CastTraitsImplUnion<UnionHeapObject>,
            UnionByteArrayWeakFixedArray,
            FixedArray,
            (),
            false,
            (),
            FixedArray,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<UnionHeapObject, UnionByteArrayWeakFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedFixedArrayReadOnlyUnion
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedFixedArrayReadOnlyUnion,
            CastTraitsImplUnion<UnionHeapObject>,
            UnionByteArrayWeakFixedArrayReadOnly,
            ReadOnly<FixedArray>,
            (),
            false,
            (),
            ReadOnly<FixedArray>,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<UnionHeapObject, UnionByteArrayFixedArrayWeak, (), (), (), (), (), (), false>
    for TaggedFixedArrayWeakUnionByteArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedFixedArrayWeakUnionByteArray,
            CastTraitsImplUnion<UnionHeapObject>,
            UnionByteArrayFixedArrayWeak,
            FixedArray,
            (),
            false,
            (),
            FixedArray,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy> Is<UnionHeapObject, Weak<T>, (), (), (), (), (), (), false> for TaggedWeak<Weak<T>> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedWeak<Weak<T>>,
            CastTraitsImplUnion<UnionHeapObject>,
            Weak<T>,
            (),
            (),
            false,
            (),
            (),
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

#[cfg(feature = "unittests")]
impl Is<UnionHeapObject, Weak<HeapObject>, (), (), (), (), (), (), false> for TaggedHeapObjectWeak {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObjectWeak,
            CastTraitsImplUnion<UnionHeapObject>,
            Weak<HeapObject>,
            (),
            (),
            false,
            (),
            (),
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy> Is<UnionByteArrayWeakFixedArrayWeak, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            Tagged<T>,
            CastTraitsImplUnion<UnionByteArrayWeakFixedArrayWeak>,
            T,
            (),
            (),
            false,
            (),
            CastTraitsImplWeak<Weak<FixedArray>>,
            (),
            false,
            (),
            CastTraitsImplWeak<Weak<ByteArray>>,
            (),
            (),
        >(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayWeak, ClearedWeakValue, (), (), (), (), (), (), false> for TaggedClearedWeakValue {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedClearedWeakValue,
            CastTraitsImplUnion<UnionByteArrayWeakFixedArrayWeak>,
            ClearedWeakValue,
            (),
            (),
            false,
            (),
            CastTraitsImplWeak<Weak<FixedArray>>,
            (),
            true,
            (),
            CastTraitsImplWeak<Weak<ByteArray>>,
            (),
            (),
        >(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayWeak, ReadOnly<ByteArray>, (), (), (), (), (), (), false>
    for TaggedByteArrayReadOnly
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedByteArrayReadOnly,
            CastTraitsImplUnion<UnionByteArrayWeakFixedArrayWeak>,
            ReadOnly<ByteArray>,
            (),
            (),
            false,
            (),
            CastTraitsImplWeak<Weak<FixedArray>>,
            (),
            false,
            (),
            CastTraitsImplWeak<Weak<ByteArray>>,
            (),
            (),
        >(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayWeak, ReadOnly<FixedArray>, (), (), (), (), (), (), false>
    for TaggedFixedArrayReadOnly
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedFixedArrayReadOnly,
            CastTraitsImplUnion<UnionByteArrayWeakFixedArrayWeak>,
            ReadOnly<FixedArray>,
            (),
            (),
            false,
            (),
            CastTraitsImplWeak<Weak<FixedArray>>,
            (),
            false,
            (),
            CastTraitsImplWeak<Weak<ByteArray>>,
            (),
            (),
        >(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayWeak, ReadOnly<HeapObject>, (), (), (), (), (), (), false>
    for TaggedHeapObjectReadOnly
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObjectReadOnly,
            CastTraitsImplUnion<UnionByteArrayWeakFixedArrayWeak>,
            ReadOnly<HeapObject>,
            (),
            (),
            false,
            (),
            CastTraitsImplWeak<Weak<FixedArray>>,
            (),
            false,
            (),
            CastTraitsImplWeak<Weak<ByteArray>>,
            (),
            (),
        >(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayWeak, Smi, (), (), (), (), (), (), false> for TaggedSmi {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedSmi,
            CastTraitsImplUnion<UnionByteArrayWeakFixedArrayWeak>,
            Smi,
            (),
            (),
            false,
            (),
            CastTraitsImplWeak<Weak<FixedArray>>,
            (),
            false,
            (),
            CastTraitsImplWeak<Weak<ByteArray>>,
            (),
            (),
        >(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayWeak, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedFixedArrayUnionByteArray,
            CastTraitsImplUnion<UnionByteArrayWeakFixedArrayWeak>,
            Union<FixedArray, ByteArray>,
            (),
            (),
            false,
            (),
            CastTraitsImplWeak<Weak<FixedArray>>,
            (),
            false,
            (),
            CastTraitsImplWeak<Weak<ByteArray>>,
            (),
            (),
        >(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayWeak, UnionByteArrayFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedUnion<UnionByteArrayFixedArrayReadOnly>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedUnion<UnionByteArrayFixedArrayReadOnly>,
            CastTraitsImplUnion<UnionByteArrayWeakFixedArrayWeak>,
            UnionByteArrayFixedArrayReadOnly,
            (),
            (),
            false,
            (),
            CastTraitsImplWeak<Weak<FixedArray>>,
            (),
            false,
            (),
            CastTraitsImplWeak<Weak<ByteArray>>,
            (),
            (),
        >(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayWeak, Union<Smi, FixedArray>, (), (), (), (), (), (), false>
    for TaggedSmiUnionFixedArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedSmiUnionFixedArray,
            CastTraitsImplUnion<UnionByteArrayWeakFixedArrayWeak>,
            Union<Smi, FixedArray>,
            (),
            (),
            false,
            (),
            CastTraitsImplWeak<Weak<FixedArray>>,
            (),
            false,
            (),
            CastTraitsImplWeak<Weak<ByteArray>>,
            (),
            (),
        >(value)
    }
}

impl Is<WasmFuncRef, Object, (), (), (), (), (), (), false> for TaggedObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedObject,
            CastTraitsImpl<WasmFuncRef>,
            Object,
            CastTraitsWasmFuncRef,
            (),
            false,
            (),
            CastTraitsWasmFuncRef,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<WasmImportData, Object, (), (), (), (), (), (), false> for TaggedObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedObject,
            CastTraitsImpl<WasmImportData>,
            Object,
            CastTraitsWasmImportData,
            (),
            false,
            (),
            CastTraitsWasmImportData,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<WasmInstanceObject, Object, (), (), (), (), (), (), false> for TaggedObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedObject,
            CastTraitsImpl<WasmInstanceObject>,
            Object,
            CastTraitsWasmInstanceObject,
            (),
            false,
            (),
            CastTraitsWasmInstanceObject,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<WasmModuleObject, Object, (), (), (), (), (), (), false> for TaggedObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedObject,
            CastTraitsImpl<WasmModuleObject>,
            Object,
            CastTraitsWasmModuleObject,
            (),
            false,
            (),
            CastTraitsWasmModuleObject,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<WasmNull, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<WasmNull>,
            HeapObject,
            CastTraitsWasmNull,
            (),
            false,
            (),
            CastTraitsWasmNull,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<WasmObject, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<WasmObject>,
            HeapObject,
            CastTraitsWasmObject,
            (),
            false,
            (),
            CastTraitsWasmObject,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl Is<WasmTrustedInstanceData, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            TaggedHeapObject,
            CastTraitsImpl<WasmTrustedInstanceData>,
            HeapObject,
            CastTraitsWasmTrustedInstanceData,
            (),
            false,
            (),
            CastTraitsWasmTrustedInstanceData,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy, V: Copy, const N: bool> Is<Weak<T>, U, (), (), (), (), (), (), N> for V {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<V, CastTraitsImplWeak<Weak<T>>, U, (), (), N, (), (), (), N, (), (), (), ()>(value)
    }
}

impl Is<Union<Code, BytecodeArray>, UnionBytecodeArray, (), (), (), (), (), (), false>
    for TaggedUnion<UnionBytecodeArray>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged::<
            UnionBytecodeArray,
            TaggedHeapObject,
            Code,
            BytecodeArray,
            CastTraitsCode,
            (),
            CastTraitsBytecodeArray,
            (),
        >(value)
    }
}

impl Is<Union<FixedArray, ByteArray>, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged::<
            Union<FixedArray, ByteArray>,
            TaggedHeapObject,
            FixedArray,
            ByteArray,
            CastTraitsFixedArray,
            (),
            CastTraitsByteArray,
            (),
        >(value)
    }
}

impl Is<Union<FixedArray, ByteArray>, UnionByteArrayFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedUnion<UnionByteArrayFixedArrayReadOnly>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged::<
            UnionByteArrayFixedArrayReadOnly,
            TaggedHeapObject,
            FixedArray,
            ByteArray,
            CastTraitsFixedArray,
            (),
            CastTraitsByteArray,
            (),
        >(value)
    }
}

impl Is<Union<FixedArray, ByteArray>, Union<Smi, FixedArray>, (), (), (), (), (), (), false>
    for TaggedSmiUnionFixedArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged::<
            Union<Smi, FixedArray>,
            TaggedObject,
            FixedArray,
            ByteArray,
            CastTraitsFixedArray,
            (),
            CastTraitsByteArray,
            (),
        >(value)
    }
}

impl Is<UnionByteArrayFixedArrayReadOnly, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged::<
            Union<FixedArray, ByteArray>,
            TaggedHeapObject,
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            CastTraitsByteArray,
            (),
        >(value)
    }
}

impl Is<UnionByteArrayFixedArrayReadOnly, UnionByteArrayFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedUnion<UnionByteArrayFixedArrayReadOnly>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged::<
            UnionByteArrayFixedArrayReadOnly,
            TaggedHeapObject,
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            CastTraitsByteArray,
            (),
        >(value)
    }
}

impl Is<UnionByteArrayFixedArrayReadOnly, Union<Smi, FixedArray>, (), (), (), (), (), (), false>
    for TaggedSmiUnionFixedArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged::<
            Union<Smi, FixedArray>,
            TaggedObject,
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            CastTraitsByteArray,
            (),
        >(value)
    }
}

impl Is<Union<Smi, FixedArray>, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged::<
            Union<FixedArray, ByteArray>,
            TaggedHeapObject,
            Smi,
            FixedArray,
            CastTraitsSmi,
            (),
            CastTraitsFixedArray,
            (),
        >(value)
    }
}

impl Is<Union<Smi, FixedArray>, UnionByteArrayFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedUnion<UnionByteArrayFixedArrayReadOnly>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged::<
            UnionByteArrayFixedArrayReadOnly,
            TaggedHeapObject,
            Smi,
            FixedArray,
            CastTraitsSmi,
            (),
            CastTraitsFixedArray,
            (),
        >(value)
    }
}

impl Is<Union<Smi, FixedArray>, Union<Smi, FixedArray>, (), (), (), (), (), (), false> for TaggedSmiUnionFixedArray {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged::<
            Union<Smi, FixedArray>,
            TaggedObject,
            Smi,
            FixedArray,
            CastTraitsSmi,
            (),
            CastTraitsFixedArray,
            (),
        >(value)
    }
}

impl Is<Union<Smi, HeapNumber>, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged::<
            Union<FixedArray, ByteArray>,
            TaggedHeapObject,
            Smi,
            HeapNumber,
            CastTraitsSmi,
            (),
            CastTraitsHeapNumber,
            (),
        >(value)
    }
}

impl Is<Union<Smi, HeapNumber>, UnionByteArrayFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedUnion<UnionByteArrayFixedArrayReadOnly>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged::<
            UnionByteArrayFixedArrayReadOnly,
            TaggedHeapObject,
            Smi,
            HeapNumber,
            CastTraitsSmi,
            (),
            CastTraitsHeapNumber,
            (),
        >(value)
    }
}

impl Is<Union<Smi, HeapNumber>, Union<Smi, FixedArray>, (), (), (), (), (), (), false> for TaggedSmiUnionFixedArray {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged::<
            Union<Smi, FixedArray>,
            TaggedObject,
            Smi,
            HeapNumber,
            CastTraitsSmi,
            (),
            CastTraitsHeapNumber,
            (),
        >(value)
    }
}

impl Is<UnionFixedArrayReadOnly, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged::<
            Union<FixedArray, ByteArray>,
            TaggedHeapObject,
            Smi,
            ReadOnly<FixedArray>,
            CastTraitsSmi,
            (),
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

impl Is<UnionFixedArrayReadOnly, UnionByteArrayFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedUnion<UnionByteArrayFixedArrayReadOnly>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged::<
            UnionByteArrayFixedArrayReadOnly,
            TaggedHeapObject,
            Smi,
            ReadOnly<FixedArray>,
            CastTraitsSmi,
            (),
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

impl Is<UnionFixedArrayReadOnly, Union<Smi, FixedArray>, (), (), (), (), (), (), false> for TaggedSmiUnionFixedArray {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged::<
            Union<Smi, FixedArray>,
            TaggedObject,
            Smi,
            ReadOnly<FixedArray>,
            CastTraitsSmi,
            (),
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

impl<T: Copy> Is<Union<FixedArray, ByteArray>, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union::<T, FixedArray, ByteArray, CastTraitsFixedArray, (), CastTraitsByteArray, ()>(value)
    }
}

impl<T: Copy> Is<UnionByteArrayFixedArrayReadOnly, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union::<
            T,
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            CastTraitsByteArray,
            (),
        >(value)
    }
}

impl<T: Copy> Is<Union<Smi, FixedArray>, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union::<T, Smi, FixedArray, CastTraitsSmi, (), CastTraitsFixedArray, ()>(value)
    }
}

impl<T: Copy> Is<Union<Smi, HeapNumber>, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union::<T, Smi, HeapNumber, CastTraitsSmi, (), CastTraitsHeapNumber, ()>(value)
    }
}

impl<T: Copy> Is<UnionFixedArrayReadOnly, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union::<
            T,
            Smi,
            ReadOnly<FixedArray>,
            CastTraitsSmi,
            (),
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

impl Is<Union<FixedArray, ByteArray>, ClearedWeakValue, (), (), (), (), (), (), false> for TaggedClearedWeakValue {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_cleared_weak_value::<FixedArray, ByteArray>(value) }
}

impl Is<UnionByteArrayFixedArrayReadOnly, ClearedWeakValue, (), (), (), (), (), (), false> for TaggedClearedWeakValue {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_cleared_weak_value::<ReadOnly<FixedArray>, ByteArray>(value) }
}

impl Is<Union<Smi, FixedArray>, ClearedWeakValue, (), (), (), (), (), (), false> for TaggedClearedWeakValue {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_cleared_weak_value::<Smi, FixedArray>(value) }
}

impl Is<Union<Smi, HeapNumber>, ClearedWeakValue, (), (), (), (), (), (), false> for TaggedClearedWeakValue {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_cleared_weak_value::<Smi, HeapNumber>(value) }
}

impl Is<UnionFixedArrayReadOnly, ClearedWeakValue, (), (), (), (), (), (), false> for TaggedClearedWeakValue {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_cleared_weak_value::<Smi, ReadOnly<FixedArray>>(value) }
}

impl Is<Union<FixedArray, ByteArray>, ReadOnly<ByteArray>, (), (), (), (), (), (), false> for TaggedByteArrayReadOnly {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_read_only::<ByteArray, FixedArray, ByteArray, CastTraitsFixedArray, (), CastTraitsByteArray, ()>(value)
    }
}

impl Is<Union<FixedArray, ByteArray>, ReadOnly<FixedArray>, (), (), (), (), (), (), false>
    for TaggedFixedArrayReadOnly
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_read_only::<FixedArray, FixedArray, ByteArray, CastTraitsFixedArray, (), CastTraitsByteArray, ()>(
            value,
        )
    }
}

impl Is<UnionByteArrayFixedArrayReadOnly, ReadOnly<ByteArray>, (), (), (), (), (), (), false>
    for TaggedByteArrayReadOnly
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_read_only::<
            ByteArray,
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            CastTraitsByteArray,
            (),
        >(value)
    }
}

impl Is<UnionByteArrayFixedArrayReadOnly, ReadOnly<FixedArray>, (), (), (), (), (), (), false>
    for TaggedFixedArrayReadOnly
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_read_only::<
            FixedArray,
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            CastTraitsByteArray,
            (),
        >(value)
    }
}

impl Is<Union<Smi, FixedArray>, ReadOnly<ByteArray>, (), (), (), (), (), (), false> for TaggedByteArrayReadOnly {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_read_only::<ByteArray, Smi, FixedArray, CastTraitsSmi, (), CastTraitsFixedArray, ()>(value)
    }
}

impl Is<Union<Smi, FixedArray>, ReadOnly<FixedArray>, (), (), (), (), (), (), false> for TaggedFixedArrayReadOnly {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_read_only::<FixedArray, Smi, FixedArray, CastTraitsSmi, (), CastTraitsFixedArray, ()>(value)
    }
}

impl Is<Union<Smi, HeapNumber>, ReadOnly<ByteArray>, (), (), (), (), (), (), false> for TaggedByteArrayReadOnly {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_read_only::<ByteArray, Smi, HeapNumber, CastTraitsSmi, (), CastTraitsHeapNumber, ()>(value)
    }
}

impl Is<Union<Smi, HeapNumber>, ReadOnly<FixedArray>, (), (), (), (), (), (), false> for TaggedFixedArrayReadOnly {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_read_only::<FixedArray, Smi, HeapNumber, CastTraitsSmi, (), CastTraitsHeapNumber, ()>(value)
    }
}

impl Is<UnionFixedArrayReadOnly, ReadOnly<ByteArray>, (), (), (), (), (), (), false> for TaggedByteArrayReadOnly {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_read_only::<
            ByteArray,
            Smi,
            ReadOnly<FixedArray>,
            CastTraitsSmi,
            (),
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

impl Is<UnionFixedArrayReadOnly, ReadOnly<FixedArray>, (), (), (), (), (), (), false> for TaggedFixedArrayReadOnly {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_read_only::<
            FixedArray,
            Smi,
            ReadOnly<FixedArray>,
            CastTraitsSmi,
            (),
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

impl Is<Union<FixedArray, ByteArray>, ReadOnly<HeapObject>, (), (), (), (), (), (), false>
    for TaggedHeapObjectReadOnly
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_heap_object_read_only::<FixedArray, ByteArray, CastTraitsFixedArray, (), CastTraitsByteArray, ()>(
            value,
        )
    }
}

impl Is<UnionByteArrayFixedArrayReadOnly, ReadOnly<HeapObject>, (), (), (), (), (), (), false>
    for TaggedHeapObjectReadOnly
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_heap_object_read_only::<
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            CastTraitsByteArray,
            (),
        >(value)
    }
}

impl Is<Union<Smi, FixedArray>, ReadOnly<HeapObject>, (), (), (), (), (), (), false> for TaggedHeapObjectReadOnly {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_heap_object_read_only::<Smi, FixedArray, CastTraitsSmi, (), CastTraitsFixedArray, ()>(value)
    }
}

impl Is<Union<Smi, HeapNumber>, ReadOnly<HeapObject>, (), (), (), (), (), (), false> for TaggedHeapObjectReadOnly {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_heap_object_read_only::<Smi, HeapNumber, CastTraitsSmi, (), CastTraitsHeapNumber, ()>(value)
    }
}

impl Is<UnionFixedArrayReadOnly, ReadOnly<HeapObject>, (), (), (), (), (), (), false> for TaggedHeapObjectReadOnly {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_heap_object_read_only::<
            Smi,
            ReadOnly<FixedArray>,
            CastTraitsSmi,
            (),
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

impl Is<Union<FixedArray, ByteArray>, Smi, (), (), (), (), (), (), false> for TaggedSmi {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_smi::<FixedArray, ByteArray, CastTraitsFixedArray, (), CastTraitsByteArray, ()>(value)
    }
}

impl Is<UnionByteArrayFixedArrayReadOnly, Smi, (), (), (), (), (), (), false> for TaggedSmi {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_smi::<
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            CastTraitsByteArray,
            (),
        >(value)
    }
}

impl Is<Union<Smi, FixedArray>, Smi, (), (), (), (), (), (), false> for TaggedSmi {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_smi::<Smi, FixedArray, CastTraitsSmi, (), CastTraitsFixedArray, ()>(value)
    }
}

impl Is<Union<Smi, HeapNumber>, Smi, (), (), (), (), (), (), false> for TaggedSmi {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_smi::<Smi, HeapNumber, CastTraitsSmi, (), CastTraitsHeapNumber, ()>(value)
    }
}

impl Is<UnionFixedArrayReadOnly, Smi, (), (), (), (), (), (), false> for TaggedSmi {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_smi::<
            Smi,
            ReadOnly<FixedArray>,
            CastTraitsSmi,
            (),
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

impl Is<Union<FixedArray, ByteArray>, UnionByteArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_2::<
            FixedArray,
            Weak<ByteArray>,
            FixedArray,
            CastTraitsFixedArray,
            TaggedHeapObject,
            (),
            FixedArray,
            ByteArray,
        >(value)
    }
}

impl Is<Union<FixedArray, ByteArray>, UnionByteArrayWeakFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedFixedArrayReadOnlyUnion
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_2::<
            ReadOnly<FixedArray>,
            Weak<ByteArray>,
            FixedArray,
            CastTraitsFixedArray,
            TaggedHeapObject,
            (),
            ReadOnly<FixedArray>,
            ByteArray,
        >(value)
    }
}

impl Is<Union<FixedArray, ByteArray>, UnionFixedArrayWeakSmi, (), (), (), (), (), (), false>
    for TaggedSmiUnionFixedArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_2::<
            Smi,
            Weak<FixedArray>,
            FixedArray,
            CastTraitsFixedArray,
            TaggedObject,
            (),
            Smi,
            FixedArray,
        >(value)
    }
}

impl<T: Copy> Is<Union<FixedArray, ByteArray>, Union<Weak<FixedArray>, T>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_2::<
            Weak<FixedArray>,
            T,
            FixedArray,
            CastTraitsFixedArray,
            TaggedHeapObject,
            (),
            FixedArray,
            ByteArray,
        >(value)
    }
}

impl Is<UnionByteArrayFixedArrayReadOnly, UnionByteArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_2::<
            FixedArray,
            Weak<ByteArray>,
            ReadOnly<FixedArray>,
            CastTraits<ReadOnly<FixedArray>>,
            TaggedHeapObject,
            CastTraitsFixedArray,
            FixedArray,
            ByteArray,
        >(value)
    }
}

impl Is<UnionByteArrayFixedArrayReadOnly, UnionByteArrayWeakFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedFixedArrayReadOnlyUnion
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_2::<
            ReadOnly<FixedArray>,
            Weak<ByteArray>,
            ReadOnly<FixedArray>,
            CastTraits<ReadOnly<FixedArray>>,
            TaggedHeapObject,
            CastTraitsFixedArray,
            ReadOnly<FixedArray>,
            ByteArray,
        >(value)
    }
}

impl Is<UnionByteArrayFixedArrayReadOnly, UnionFixedArrayWeakSmi, (), (), (), (), (), (), false>
    for TaggedSmiUnionFixedArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_2::<
            Smi,
            Weak<FixedArray>,
            ReadOnly<FixedArray>,
            CastTraits<ReadOnly<FixedArray>>,
            TaggedObject,
            CastTraitsFixedArray,
            Smi,
            FixedArray,
        >(value)
    }
}

impl<T: Copy> Is<UnionByteArrayFixedArrayReadOnly, Union<Weak<FixedArray>, T>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_2::<
            Weak<FixedArray>,
            T,
            ReadOnly<FixedArray>,
            CastTraits<ReadOnly<FixedArray>>,
            TaggedHeapObject,
            CastTraitsFixedArray,
            FixedArray,
            ByteArray,
        >(value)
    }
}

impl Is<Union<FixedArray, ByteArray>, UnionFixedArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionFixedArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_fixed_array_union::<FixedArray, CastTraitsFixedArray, ()>(value) }
}

impl Is<UnionByteArrayFixedArrayReadOnly, UnionFixedArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionFixedArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_fixed_array_union::<ReadOnly<FixedArray>, CastTraits<ReadOnly<FixedArray>>, CastTraitsFixedArray>(
            value,
        )
    }
}

impl Is<Union<FixedArray, ByteArray>, UnionHeapObjectWeakHeapObject, (), (), (), (), (), (), false>
    for TaggedHeapObjectReference
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_tagged_2::<UnionHeapObjectWeakHeapObject, FixedArray, CastTraitsFixedArray, TaggedHeapObject, ()>(
            value,
        )
    }
}

impl Is<Union<FixedArray, ByteArray>, UnionHeapObject, (), (), (), (), (), (), false> for TaggedMaybeObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_tagged_2::<UnionHeapObject, FixedArray, CastTraitsFixedArray, TaggedObject, ()>(value)
    }
}

impl Is<UnionByteArrayFixedArrayReadOnly, UnionHeapObjectWeakHeapObject, (), (), (), (), (), (), false>
    for TaggedHeapObjectReference
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_tagged_2::<
            UnionHeapObjectWeakHeapObject,
            ReadOnly<FixedArray>,
            CastTraits<ReadOnly<FixedArray>>,
            TaggedHeapObject,
            CastTraitsFixedArray,
        >(value)
    }
}

impl Is<UnionByteArrayFixedArrayReadOnly, UnionHeapObject, (), (), (), (), (), (), false> for TaggedMaybeObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_tagged_2::<
            UnionHeapObject,
            ReadOnly<FixedArray>,
            CastTraits<ReadOnly<FixedArray>>,
            TaggedObject,
            CastTraitsFixedArray,
        >(value)
    }
}

impl<T: Copy> Is<Union<FixedArray, ByteArray>, Weak<T>, (), (), (), (), (), (), false> for TaggedWeak<Weak<T>> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_weak::<T, FixedArray, CastTraitsFixedArray, ()>(value) }
}

impl<T: Copy> Is<UnionByteArrayFixedArrayReadOnly, Weak<T>, (), (), (), (), (), (), false> for TaggedWeak<Weak<T>> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_weak::<T, ReadOnly<FixedArray>, CastTraits<ReadOnly<FixedArray>>, CastTraitsFixedArray>(value)
    }
}

impl Is<Union<FixedArray, ByteArray>, Weak<HeapObject>, (), (), (), (), (), (), false> for TaggedHeapObjectWeak {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_heap_object_weak::<FixedArray, CastTraitsFixedArray, ()>(value) }
}

impl Is<UnionByteArrayFixedArrayReadOnly, Weak<HeapObject>, (), (), (), (), (), (), false> for TaggedHeapObjectWeak {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_heap_object_weak::<ReadOnly<FixedArray>, CastTraits<ReadOnly<FixedArray>>, CastTraitsFixedArray>(value)
    }
}

impl<T: Copy, U: Copy> Is<Union<FixedArray, Weak<T>>, U, (), (), (), (), (), (), false> for Tagged<U> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_2::<U, FixedArray, T, CastTraitsFixedArray, ()>(value) }
}

impl<T: Copy> Is<UnionByteArrayWeakFixedArrayReadOnly, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_2::<T, ReadOnly<FixedArray>, ByteArray, CastTraits<ReadOnly<FixedArray>>, CastTraitsFixedArray>(value)
    }
}

impl<T: Copy> Is<UnionFixedArrayWeakSmi, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_2::<T, Smi, FixedArray, CastTraitsSmi, ()>(value) }
}

impl<T: Copy> Is<Union<FixedArray, Weak<T>>, ClearedWeakValue, (), (), (), (), (), (), false>
    for TaggedClearedWeakValue
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_cleared_weak_value_2::<FixedArray, T>(value) }
}

impl Is<UnionByteArrayWeakFixedArrayReadOnly, ClearedWeakValue, (), (), (), (), (), (), false>
    for TaggedClearedWeakValue
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_cleared_weak_value_2::<ReadOnly<FixedArray>, ByteArray>(value) }
}

impl Is<UnionFixedArrayWeakSmi, ClearedWeakValue, (), (), (), (), (), (), false> for TaggedClearedWeakValue {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_cleared_weak_value_2::<Smi, FixedArray>(value) }
}

impl<T: Copy> Is<Union<FixedArray, Weak<T>>, ReadOnly<ByteArray>, (), (), (), (), (), (), false>
    for TaggedByteArrayReadOnly
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_read_only_2::<ByteArray, FixedArray, T, CastTraitsFixedArray, ()>(value)
    }
}

impl<T: Copy> Is<Union<FixedArray, Weak<T>>, ReadOnly<FixedArray>, (), (), (), (), (), (), false>
    for TaggedFixedArrayReadOnly
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_read_only_2::<FixedArray, FixedArray, T, CastTraitsFixedArray, ()>(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayReadOnly, ReadOnly<ByteArray>, (), (), (), (), (), (), false>
    for TaggedByteArrayReadOnly
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_read_only_2::<
            ByteArray,
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayReadOnly, ReadOnly<FixedArray>, (), (), (), (), (), (), false>
    for TaggedFixedArrayReadOnly
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_read_only_2::<
            FixedArray,
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

impl Is<UnionFixedArrayWeakSmi, ReadOnly<ByteArray>, (), (), (), (), (), (), false> for TaggedByteArrayReadOnly {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_read_only_2::<ByteArray, Smi, FixedArray, CastTraitsSmi, ()>(value) }
}

impl Is<UnionFixedArrayWeakSmi, ReadOnly<FixedArray>, (), (), (), (), (), (), false> for TaggedFixedArrayReadOnly {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_read_only_2::<FixedArray, Smi, FixedArray, CastTraitsSmi, ()>(value) }
}

impl<T: Copy> Is<Union<FixedArray, Weak<T>>, ReadOnly<HeapObject>, (), (), (), (), (), (), false>
    for TaggedHeapObjectReadOnly
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_heap_object_read_only_2::<FixedArray, T, CastTraitsFixedArray, ()>(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayReadOnly, ReadOnly<HeapObject>, (), (), (), (), (), (), false>
    for TaggedHeapObjectReadOnly
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_heap_object_read_only_2::<
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

impl Is<UnionFixedArrayWeakSmi, ReadOnly<HeapObject>, (), (), (), (), (), (), false> for TaggedHeapObjectReadOnly {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_heap_object_read_only_2::<Smi, FixedArray, CastTraitsSmi, ()>(value) }
}

impl<T: Copy> Is<Union<FixedArray, Weak<T>>, Smi, (), (), (), (), (), (), false> for TaggedSmi {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_smi_2::<FixedArray, T, CastTraitsFixedArray, ()>(value) }
}

impl Is<UnionByteArrayWeakFixedArrayReadOnly, Smi, (), (), (), (), (), (), false> for TaggedSmi {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_smi_2::<ReadOnly<FixedArray>, ByteArray, CastTraits<ReadOnly<FixedArray>>, CastTraitsFixedArray>(value)
    }
}

impl Is<UnionFixedArrayWeakSmi, Smi, (), (), (), (), (), (), false> for TaggedSmi {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_smi_2::<Smi, FixedArray, CastTraitsSmi, ()>(value) }
}

impl<T: Copy> Is<Union<FixedArray, Weak<T>>, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_3::<FixedArray, ByteArray, TaggedHeapObject, FixedArray, T, CastTraitsFixedArray, ()>(
            value,
        )
    }
}

impl<T: Copy> Is<Union<FixedArray, Weak<T>>, UnionByteArrayFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedUnion<UnionByteArrayFixedArrayReadOnly>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_3::<
            ReadOnly<FixedArray>,
            ByteArray,
            TaggedHeapObject,
            FixedArray,
            T,
            CastTraitsFixedArray,
            (),
        >(value)
    }
}

impl<T: Copy> Is<Union<FixedArray, Weak<T>>, Union<Smi, FixedArray>, (), (), (), (), (), (), false>
    for TaggedSmiUnionFixedArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_3::<Smi, FixedArray, TaggedObject, FixedArray, T, CastTraitsFixedArray, ()>(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayReadOnly, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_3::<
            FixedArray,
            ByteArray,
            TaggedHeapObject,
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayReadOnly, UnionByteArrayFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedUnion<UnionByteArrayFixedArrayReadOnly>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_3::<
            ReadOnly<FixedArray>,
            ByteArray,
            TaggedHeapObject,
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayReadOnly, Union<Smi, FixedArray>, (), (), (), (), (), (), false>
    for TaggedSmiUnionFixedArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_3::<
            Smi,
            FixedArray,
            TaggedObject,
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

impl Is<UnionFixedArrayWeakSmi, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_3::<FixedArray, ByteArray, TaggedHeapObject, Smi, FixedArray, CastTraitsSmi, ()>(
            value,
        )
    }
}

impl Is<UnionFixedArrayWeakSmi, UnionByteArrayFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedUnion<UnionByteArrayFixedArrayReadOnly>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_3::<
            ReadOnly<FixedArray>,
            ByteArray,
            TaggedHeapObject,
            Smi,
            FixedArray,
            CastTraitsSmi,
            (),
        >(value)
    }
}

impl Is<UnionFixedArrayWeakSmi, Union<Smi, FixedArray>, (), (), (), (), (), (), false> for TaggedSmiUnionFixedArray {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_3::<Smi, FixedArray, TaggedObject, Smi, FixedArray, CastTraitsSmi, ()>(value)
    }
}

impl<T: Copy, U: Copy> Is<Union<FixedArray, Weak<T>>, UnionByteArrayWeakFixedArray, U, (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArrayWeak
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_4::<
            FixedArray,
            Weak<ByteArray>,
            FixedArray,
            T,
            CastTraitsFixedArray,
            (),
            FixedArray,
            U,
        >(value)
    }
}

impl<T: Copy, U: Copy>
    Is<Union<FixedArray, Weak<T>>, UnionByteArrayWeakFixedArrayReadOnly, U, (), (), (), (), (), false>
    for TaggedFixedArrayReadOnlyUnion
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_4::<
            ReadOnly<FixedArray>,
            Weak<ByteArray>,
            FixedArray,
            T,
            CastTraitsFixedArray,
            (),
            ReadOnly<FixedArray>,
            U,
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<Union<FixedArray, Weak<T>>, UnionByteArrayFixedArrayWeak, U, (), (), (), (), (), false>
    for TaggedFixedArrayWeakUnionByteArray
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_4::<
            Weak<FixedArray>,
            ByteArray,
            FixedArray,
            T,
            CastTraitsFixedArray,
            (),
            FixedArray,
            U,
        >(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayReadOnly, UnionByteArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_4::<
            FixedArray,
            Weak<ByteArray>,
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            FixedArray,
            CastTraitsByteArray,
        >(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayReadOnly, UnionByteArrayWeakFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedFixedArrayReadOnlyUnion
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_4::<
            ReadOnly<FixedArray>,
            Weak<ByteArray>,
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            ReadOnly<FixedArray>,
            CastTraitsByteArray,
        >(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayReadOnly, UnionByteArrayFixedArrayWeak, (), (), (), (), (), (), false>
    for TaggedFixedArrayWeakUnionByteArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_4::<
            Weak<FixedArray>,
            ByteArray,
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            FixedArray,
            CastTraitsByteArray,
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<Union<FixedArray, Weak<T>>, UnionFixedArrayWeakFixedArray, U, (), (), (), (), (), false>
    for TaggedFixedArrayUnionFixedArray
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_fixed_array_union_2::<FixedArray, T, CastTraitsFixedArray, (), U>(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayReadOnly, UnionFixedArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionFixedArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_fixed_array_union_2::<
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            CastTraitsByteArray,
        >(value)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Is<Union<FixedArray, Weak<T>>, UnionHeapObjectWeakHeapObject, U, (), (), (), (), (), false>
    for TaggedHeapObjectReference
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_tagged_3::<
            UnionHeapObjectWeakHeapObject,
            FixedArray,
            T,
            CastTraitsFixedArray,
            TaggedHeapObject,
            (),
            U,
        >(value)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Is<Union<FixedArray, Weak<T>>, UnionHeapObject, U, (), (), (), (), (), false>
    for TaggedMaybeObject
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_tagged_3::<UnionHeapObject, FixedArray, T, CastTraitsFixedArray, TaggedObject, (), U>(value)
    }
}

#[cfg(feature = "unittests")]
impl Is<UnionByteArrayWeakFixedArrayReadOnly, UnionHeapObjectWeakHeapObject, (), (), (), (), (), (), false>
    for TaggedHeapObjectReference
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_tagged_3::<
            UnionHeapObjectWeakHeapObject,
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            TaggedHeapObject,
            CastTraitsFixedArray,
            CastTraitsByteArray,
        >(value)
    }
}

#[cfg(feature = "unittests")]
impl Is<UnionByteArrayWeakFixedArrayReadOnly, UnionHeapObject, (), (), (), (), (), (), false> for TaggedMaybeObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_tagged_3::<
            UnionHeapObject,
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            TaggedObject,
            CastTraitsFixedArray,
            CastTraitsByteArray,
        >(value)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Is<Union<FixedArray, Weak<T>>, UnionFixedArrayWeakSmi, U, (), (), (), (), (), false>
    for TaggedSmiUnionFixedArrayWeak
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_smi_union::<FixedArray, T, CastTraitsFixedArray, (), U>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionByteArrayWeakFixedArrayReadOnly, UnionFixedArrayWeakSmi, (), (), (), (), (), (), false>
    for TaggedSmiUnionFixedArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_smi_union::<
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            CastTraitsByteArray,
        >(value)
    }
}

impl<T: Copy, U: Copy> Is<Union<FixedArray, Weak<T>>, UnionByteArrayWeakFixedArrayWeak, U, (), (), (), (), (), false>
    for TaggedFixedArrayWeakUnionByteArrayWeak
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_fixed_array_weak_union::<FixedArray, T, CastTraitsFixedArray, (), U>(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayReadOnly, UnionByteArrayWeakFixedArrayWeak, (), (), (), (), (), (), false>
    for TaggedFixedArrayWeakUnionByteArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_fixed_array_weak_union::<
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            CastTraitsByteArray,
        >(value)
    }
}

impl<T: Copy, U: Copy, V: Copy> Is<Union<FixedArray, Weak<T>>, Weak<U>, V, (), (), (), (), (), false>
    for TaggedWeak<Weak<U>>
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_weak_2::<U, FixedArray, T, CastTraitsFixedArray, (), V>(value) }
}

impl<T: Copy> Is<UnionByteArrayWeakFixedArrayReadOnly, Weak<T>, (), (), (), (), (), (), false> for TaggedWeak<Weak<T>> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_weak_2::<
            T,
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            CastTraitsByteArray,
        >(value)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Is<Union<FixedArray, Weak<T>>, Weak<HeapObject>, U, (), (), (), (), (), false>
    for TaggedHeapObjectWeak
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_heap_object_weak_2::<FixedArray, T, CastTraitsFixedArray, (), U>(value)
    }
}

#[cfg(feature = "unittests")]
impl Is<UnionByteArrayWeakFixedArrayReadOnly, Weak<HeapObject>, (), (), (), (), (), (), false>
    for TaggedHeapObjectWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_heap_object_weak_2::<
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraits<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            CastTraitsByteArray,
        >(value)
    }
}

impl Is<Union<Smi, FixedArray>, UnionByteArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_5::<
            FixedArray,
            Weak<ByteArray>,
            FixedArray,
            CastTraitsFixedArray,
            TaggedHeapObject,
            (),
            FixedArray,
            ByteArray,
        >(value)
    }
}

impl Is<Union<Smi, FixedArray>, UnionByteArrayWeakFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedFixedArrayReadOnlyUnion
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_5::<
            ReadOnly<FixedArray>,
            Weak<ByteArray>,
            FixedArray,
            CastTraitsFixedArray,
            TaggedHeapObject,
            (),
            ReadOnly<FixedArray>,
            ByteArray,
        >(value)
    }
}

impl Is<Union<Smi, FixedArray>, UnionFixedArrayWeakSmi, (), (), (), (), (), (), false>
    for TaggedSmiUnionFixedArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_5::<
            Smi,
            Weak<FixedArray>,
            FixedArray,
            CastTraitsFixedArray,
            TaggedObject,
            (),
            Smi,
            FixedArray,
        >(value)
    }
}

impl<T: Copy> Is<Union<Smi, FixedArray>, Union<Weak<FixedArray>, T>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_5::<
            Weak<FixedArray>,
            T,
            FixedArray,
            CastTraitsFixedArray,
            TaggedHeapObject,
            (),
            FixedArray,
            ByteArray,
        >(value)
    }
}

impl Is<Union<Smi, HeapNumber>, UnionByteArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_5::<
            FixedArray,
            Weak<ByteArray>,
            HeapNumber,
            CastTraitsHeapNumber,
            TaggedHeapObject,
            (),
            FixedArray,
            ByteArray,
        >(value)
    }
}

impl Is<Union<Smi, HeapNumber>, UnionByteArrayWeakFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedFixedArrayReadOnlyUnion
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_5::<
            ReadOnly<FixedArray>,
            Weak<ByteArray>,
            HeapNumber,
            CastTraitsHeapNumber,
            TaggedHeapObject,
            (),
            ReadOnly<FixedArray>,
            ByteArray,
        >(value)
    }
}

impl Is<Union<Smi, HeapNumber>, UnionFixedArrayWeakSmi, (), (), (), (), (), (), false>
    for TaggedSmiUnionFixedArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_5::<
            Smi,
            Weak<FixedArray>,
            HeapNumber,
            CastTraitsHeapNumber,
            TaggedObject,
            (),
            Smi,
            FixedArray,
        >(value)
    }
}

impl<T: Copy> Is<Union<Smi, HeapNumber>, Union<Weak<FixedArray>, T>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_5::<
            Weak<FixedArray>,
            T,
            HeapNumber,
            CastTraitsHeapNumber,
            TaggedHeapObject,
            (),
            FixedArray,
            ByteArray,
        >(value)
    }
}

impl Is<UnionFixedArrayReadOnly, UnionByteArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_5::<
            FixedArray,
            Weak<ByteArray>,
            ReadOnly<FixedArray>,
            CastTraits<ReadOnly<FixedArray>>,
            TaggedHeapObject,
            CastTraitsFixedArray,
            FixedArray,
            ByteArray,
        >(value)
    }
}

impl Is<UnionFixedArrayReadOnly, UnionByteArrayWeakFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedFixedArrayReadOnlyUnion
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_5::<
            ReadOnly<FixedArray>,
            Weak<ByteArray>,
            ReadOnly<FixedArray>,
            CastTraits<ReadOnly<FixedArray>>,
            TaggedHeapObject,
            CastTraitsFixedArray,
            ReadOnly<FixedArray>,
            ByteArray,
        >(value)
    }
}

impl Is<UnionFixedArrayReadOnly, UnionFixedArrayWeakSmi, (), (), (), (), (), (), false>
    for TaggedSmiUnionFixedArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_5::<
            Smi,
            Weak<FixedArray>,
            ReadOnly<FixedArray>,
            CastTraits<ReadOnly<FixedArray>>,
            TaggedObject,
            CastTraitsFixedArray,
            Smi,
            FixedArray,
        >(value)
    }
}

impl<T: Copy> Is<UnionFixedArrayReadOnly, Union<Weak<FixedArray>, T>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_tagged_5::<
            Weak<FixedArray>,
            T,
            ReadOnly<FixedArray>,
            CastTraits<ReadOnly<FixedArray>>,
            TaggedHeapObject,
            CastTraitsFixedArray,
            FixedArray,
            ByteArray,
        >(value)
    }
}

impl Is<Union<Smi, FixedArray>, UnionFixedArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionFixedArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_fixed_array_union_3::<FixedArray, CastTraitsFixedArray, ()>(value) }
}

impl Is<Union<Smi, HeapNumber>, UnionFixedArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionFixedArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_fixed_array_union_3::<HeapNumber, CastTraitsHeapNumber, ()>(value) }
}

impl Is<UnionFixedArrayReadOnly, UnionFixedArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionFixedArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_fixed_array_union_3::<ReadOnly<FixedArray>, CastTraits<ReadOnly<FixedArray>>, CastTraitsFixedArray>(
            value,
        )
    }
}

impl Is<Union<Smi, FixedArray>, UnionHeapObjectWeakHeapObject, (), (), (), (), (), (), false>
    for TaggedHeapObjectReference
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_tagged_4::<UnionHeapObjectWeakHeapObject, FixedArray, CastTraitsFixedArray, TaggedHeapObject, ()>(
            value,
        )
    }
}

impl Is<Union<Smi, FixedArray>, UnionHeapObject, (), (), (), (), (), (), false> for TaggedMaybeObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_tagged_4::<UnionHeapObject, FixedArray, CastTraitsFixedArray, TaggedObject, ()>(value)
    }
}

impl Is<Union<Smi, HeapNumber>, UnionHeapObjectWeakHeapObject, (), (), (), (), (), (), false>
    for TaggedHeapObjectReference
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_tagged_4::<UnionHeapObjectWeakHeapObject, HeapNumber, CastTraitsHeapNumber, TaggedHeapObject, ()>(
            value,
        )
    }
}

impl Is<Union<Smi, HeapNumber>, UnionHeapObject, (), (), (), (), (), (), false> for TaggedMaybeObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_tagged_4::<UnionHeapObject, HeapNumber, CastTraitsHeapNumber, TaggedObject, ()>(value)
    }
}

impl Is<UnionFixedArrayReadOnly, UnionHeapObjectWeakHeapObject, (), (), (), (), (), (), false>
    for TaggedHeapObjectReference
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_tagged_4::<
            UnionHeapObjectWeakHeapObject,
            ReadOnly<FixedArray>,
            CastTraits<ReadOnly<FixedArray>>,
            TaggedHeapObject,
            CastTraitsFixedArray,
        >(value)
    }
}

impl Is<UnionFixedArrayReadOnly, UnionHeapObject, (), (), (), (), (), (), false> for TaggedMaybeObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_tagged_4::<
            UnionHeapObject,
            ReadOnly<FixedArray>,
            CastTraits<ReadOnly<FixedArray>>,
            TaggedObject,
            CastTraitsFixedArray,
        >(value)
    }
}

impl<T: Copy> Is<Union<Smi, FixedArray>, Weak<T>, (), (), (), (), (), (), false> for TaggedWeak<Weak<T>> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_weak_3::<T, FixedArray, CastTraitsFixedArray, ()>(value) }
}

impl<T: Copy> Is<Union<Smi, HeapNumber>, Weak<T>, (), (), (), (), (), (), false> for TaggedWeak<Weak<T>> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_weak_3::<T, HeapNumber, CastTraitsHeapNumber, ()>(value) }
}

impl<T: Copy> Is<UnionFixedArrayReadOnly, Weak<T>, (), (), (), (), (), (), false> for TaggedWeak<Weak<T>> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_weak_3::<T, ReadOnly<FixedArray>, CastTraits<ReadOnly<FixedArray>>, CastTraitsFixedArray>(value)
    }
}

#[cfg(feature = "unittests")]
impl Is<Union<Smi, FixedArray>, Weak<HeapObject>, (), (), (), (), (), (), false> for TaggedHeapObjectWeak {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_heap_object_weak_3::<FixedArray, CastTraitsFixedArray, ()>(value) }
}

#[cfg(feature = "unittests")]
impl Is<Union<Smi, HeapNumber>, Weak<HeapObject>, (), (), (), (), (), (), false> for TaggedHeapObjectWeak {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_heap_object_weak_3::<HeapNumber, CastTraitsHeapNumber, ()>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionFixedArrayReadOnly, Weak<HeapObject>, (), (), (), (), (), (), false> for TaggedHeapObjectWeak {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_heap_object_weak_3::<ReadOnly<FixedArray>, CastTraits<ReadOnly<FixedArray>>, CastTraitsFixedArray>(
            value,
        )
    }
}

impl Is<UnionHeapNumberBigInt, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_js_any::<TaggedHeapObject, HeapObject>(value) }
}

impl Is<UnionHeapNumberBigInt, Object, (), (), (), (), (), (), false> for TaggedObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_js_any::<TaggedObject, Object>(value) }
}

impl<T: Copy> Is<UnionHeapNumberBigInt, Union<T, ByteArray>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<T, ByteArray>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_js_any_union_union_tagged::<T, ByteArray, TaggedHeapObject>(value) }
}

impl Is<UnionHeapNumberBigInt, Union<Smi, FixedArray>, (), (), (), (), (), (), false> for TaggedSmiUnionFixedArray {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_js_any_union_union_tagged::<Smi, FixedArray, TaggedObject>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionHeapNumberBigInt, UnionFixedArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionFixedArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_union_js_any(value) }
}

impl Is<UnionHeapNumberBigInt, UnionHeapObjectWeakHeapObject, (), (), (), (), (), (), false>
    for TaggedHeapObjectReference
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_js_any_union_tagged::<UnionHeapObjectWeakHeapObject, TaggedHeapObject>(value)
    }
}

impl Is<UnionHeapNumberBigInt, UnionHeapObject, (), (), (), (), (), (), false> for TaggedMaybeObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_js_any_union_tagged::<UnionHeapObject, TaggedObject>(value) }
}

impl Is<UnionHeapNumberBigInt_2, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_js_primitive::<TaggedHeapObject, HeapObject>(value) }
}

impl Is<UnionHeapNumberBigInt_2, Object, (), (), (), (), (), (), false> for TaggedObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_js_primitive::<TaggedObject, Object>(value) }
}

impl<T: Copy> Is<UnionHeapNumberBigInt_2, Union<T, ByteArray>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<T, ByteArray>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_js_primitive_union_union_tagged::<T, ByteArray, TaggedHeapObject>(value) }
}

impl Is<UnionHeapNumberBigInt_2, Union<Smi, FixedArray>, (), (), (), (), (), (), false> for TaggedSmiUnionFixedArray {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_js_primitive_union_union_tagged::<Smi, FixedArray, TaggedObject>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionHeapNumberBigInt_2, UnionFixedArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionFixedArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_union_js_primitive(value) }
}

impl Is<UnionHeapNumberBigInt_2, UnionHeapObjectWeakHeapObject, (), (), (), (), (), (), false>
    for TaggedHeapObjectReference
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_js_primitive_union_tagged::<UnionHeapObjectWeakHeapObject, TaggedHeapObject>(value)
    }
}

impl Is<UnionHeapNumberBigInt_2, UnionHeapObject, (), (), (), (), (), (), false> for TaggedMaybeObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_js_primitive_union_tagged::<UnionHeapObject, TaggedObject>(value) }
}

impl Is<UnionHeapObject, HeapObject, (), (), (), (), (), (), false> for TaggedHeapObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_maybe_object::<TaggedHeapObject, HeapObject>(value) }
}

impl Is<UnionHeapObject, Object, (), (), (), (), (), (), false> for TaggedObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_maybe_object::<TaggedObject, Object>(value) }
}

impl<T: Copy> Is<UnionHeapObject, Union<T, ByteArray>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<T, ByteArray>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_maybe_object_union_union_tagged::<T, ByteArray, TaggedHeapObject>(value) }
}

impl Is<UnionHeapObject, Union<Smi, FixedArray>, (), (), (), (), (), (), false> for TaggedSmiUnionFixedArray {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_maybe_object_union_union_tagged::<Smi, FixedArray, TaggedObject>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionHeapObject, UnionFixedArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionFixedArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_union_maybe_object(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionHeapObject, UnionHeapObjectWeakHeapObject, (), (), (), (), (), (), false> for TaggedHeapObjectReference {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_maybe_object_union_tagged::<UnionHeapObjectWeakHeapObject, TaggedHeapObject>(value)
    }
}

#[cfg(feature = "unittests")]
impl Is<UnionHeapObject, UnionHeapObject, (), (), (), (), (), (), false> for TaggedMaybeObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_maybe_object_union_tagged::<UnionHeapObject, TaggedObject>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionHeapObject, UnionFixedArrayWeakSmi, (), (), (), (), (), (), false> for TaggedSmiUnionFixedArrayWeak {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_smi_union_maybe_object(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionHeapObject, UnionByteArrayWeakFixedArrayWeak, (), (), (), (), (), (), false>
    for TaggedFixedArrayWeakUnionByteArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_weak_union_maybe_object(value) }
}

impl Is<UnionFixedArrayWeakSmi, UnionByteArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_smi_union_union_tagged::<FixedArray, Weak<ByteArray>>(value) }
}

impl Is<UnionFixedArrayWeakSmi, UnionByteArrayWeakFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedFixedArrayReadOnlyUnion
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_smi_union_union_tagged::<ReadOnly<FixedArray>, Weak<ByteArray>>(value) }
}

impl Is<UnionFixedArrayWeakSmi, UnionByteArrayFixedArrayWeak, (), (), (), (), (), (), false>
    for TaggedFixedArrayWeakUnionByteArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_smi_union_union_tagged::<Weak<FixedArray>, ByteArray>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionFixedArrayWeakSmi, UnionFixedArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionFixedArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_union_smi(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionFixedArrayWeakSmi, UnionHeapObjectWeakHeapObject, (), (), (), (), (), (), false>
    for TaggedHeapObjectReference
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_smi_union_tagged::<UnionHeapObjectWeakHeapObject>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionFixedArrayWeakSmi, UnionHeapObject, (), (), (), (), (), (), false> for TaggedMaybeObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_smi_union_tagged::<UnionHeapObject>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionFixedArrayWeakSmi, UnionFixedArrayWeakSmi, (), (), (), (), (), (), false>
    for TaggedSmiUnionFixedArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_smi_union_tagged::<UnionFixedArrayWeakSmi>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionFixedArrayWeakSmi, UnionByteArrayWeakFixedArrayWeak, (), (), (), (), (), (), false>
    for TaggedFixedArrayWeakUnionByteArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_weak_union_smi(value) }
}

impl<T: Copy> Is<UnionFixedArrayWeakSmi, Weak<T>, (), (), (), (), (), (), false> for TaggedWeak<Weak<T>> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_smi_union_weak_tagged::<T>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionFixedArrayWeakSmi, Weak<HeapObject>, (), (), (), (), (), (), false> for TaggedHeapObjectWeak {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_heap_object_weak_smi_union(value) }
}

impl<U: Copy> Is<UnionByteArrayFixedArrayWeak, U, (), (), (), (), (), (), false> for Tagged<U> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_2::<U>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionByteArrayFixedArrayWeak, ClearedWeakValue, (), (), (), (), (), (), false> for TaggedClearedWeakValue {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { casting::is_cleared_weak_value(value) }
}

impl Is<UnionByteArrayFixedArrayWeak, ReadOnly<ByteArray>, (), (), (), (), (), (), false> for TaggedByteArrayReadOnly {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_read_only::<ByteArray>(value) }
}

impl Is<UnionByteArrayFixedArrayWeak, ReadOnly<FixedArray>, (), (), (), (), (), (), false>
    for TaggedFixedArrayReadOnly
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_read_only::<FixedArray>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionByteArrayFixedArrayWeak, ReadOnly<HeapObject>, (), (), (), (), (), (), false>
    for TaggedHeapObjectReadOnly
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_heap_object_read_only_fixed_array(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionByteArrayFixedArrayWeak, Smi, (), (), (), (), (), (), false> for TaggedSmi {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { casting::is_smi(value) }
}

impl Is<UnionByteArrayFixedArrayWeak, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_fixed_array_union_union_tagged::<FixedArray, ByteArray, TaggedHeapObject>(value)
    }
}

impl Is<UnionByteArrayFixedArrayWeak, UnionByteArrayFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedUnion<UnionByteArrayFixedArrayReadOnly>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_fixed_array_union_union_tagged::<ReadOnly<FixedArray>, ByteArray, TaggedHeapObject>(value)
    }
}

impl Is<UnionByteArrayFixedArrayWeak, Union<Smi, FixedArray>, (), (), (), (), (), (), false>
    for TaggedSmiUnionFixedArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_union_union_tagged::<Smi, FixedArray, TaggedObject>(value) }
}

impl Is<UnionByteArrayFixedArrayWeak, UnionByteArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_fixed_array_union_union_tagged_2::<FixedArray, Weak<ByteArray>, FixedArray>(value)
    }
}

impl Is<UnionByteArrayFixedArrayWeak, UnionByteArrayWeakFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedFixedArrayReadOnlyUnion
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_fixed_array_union_union_tagged_2::<ReadOnly<FixedArray>, Weak<ByteArray>, ReadOnly<FixedArray>>(value)
    }
}

impl Is<UnionByteArrayFixedArrayWeak, UnionByteArrayFixedArrayWeak, (), (), (), (), (), (), false>
    for TaggedFixedArrayWeakUnionByteArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_fixed_array_union_union_tagged_2::<Weak<FixedArray>, ByteArray, FixedArray>(value)
    }
}

#[cfg(feature = "unittests")]
impl Is<UnionByteArrayFixedArrayWeak, UnionFixedArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionFixedArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_union_fixed_array(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionByteArrayFixedArrayWeak, UnionHeapObjectWeakHeapObject, (), (), (), (), (), (), false>
    for TaggedHeapObjectReference
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_fixed_array_union_tagged::<UnionHeapObjectWeakHeapObject, TaggedHeapObject>(value)
    }
}

#[cfg(feature = "unittests")]
impl Is<UnionByteArrayFixedArrayWeak, UnionHeapObject, (), (), (), (), (), (), false> for TaggedMaybeObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_union_tagged::<UnionHeapObject, TaggedObject>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionByteArrayFixedArrayWeak, UnionFixedArrayWeakSmi, (), (), (), (), (), (), false>
    for TaggedSmiUnionFixedArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_smi_union_fixed_array(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionByteArrayFixedArrayWeak, UnionByteArrayWeakFixedArrayWeak, (), (), (), (), (), (), false>
    for TaggedFixedArrayWeakUnionByteArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_weak_union_fixed_array(value) }
}

impl<T: Copy> Is<UnionByteArrayFixedArrayWeak, Weak<T>, (), (), (), (), (), (), false> for TaggedWeak<Weak<T>> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_weak::<T>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionByteArrayFixedArrayWeak, Weak<HeapObject>, (), (), (), (), (), (), false> for TaggedHeapObjectWeak {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_heap_object_weak_fixed_array(value) }
}

impl Is<UnionByteArrayWeakFixedArrayWeak, UnionByteArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionByteArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_union_union_tagged_3::<FixedArray, Weak<ByteArray>>(value) }
}

impl Is<UnionByteArrayWeakFixedArrayWeak, UnionByteArrayWeakFixedArrayReadOnly, (), (), (), (), (), (), false>
    for TaggedFixedArrayReadOnlyUnion
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_fixed_array_union_union_tagged_3::<ReadOnly<FixedArray>, Weak<ByteArray>>(value)
    }
}

impl Is<UnionByteArrayWeakFixedArrayWeak, UnionByteArrayFixedArrayWeak, (), (), (), (), (), (), false>
    for TaggedFixedArrayWeakUnionByteArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_union_union_tagged_3::<Weak<FixedArray>, ByteArray>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionByteArrayWeakFixedArrayWeak, UnionFixedArrayWeakFixedArray, (), (), (), (), (), (), false>
    for TaggedFixedArrayUnionFixedArray
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_union_fixed_array_2(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionByteArrayWeakFixedArrayWeak, UnionHeapObjectWeakHeapObject, (), (), (), (), (), (), false>
    for TaggedHeapObjectReference
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_union_tagged_2::<UnionHeapObjectWeakHeapObject>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionByteArrayWeakFixedArrayWeak, UnionHeapObject, (), (), (), (), (), (), false> for TaggedMaybeObject {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_union_tagged_2::<UnionHeapObject>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionByteArrayWeakFixedArrayWeak, UnionFixedArrayWeakSmi, (), (), (), (), (), (), false>
    for TaggedSmiUnionFixedArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_union_tagged_2::<UnionFixedArrayWeakSmi>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionByteArrayWeakFixedArrayWeak, UnionByteArrayWeakFixedArrayWeak, (), (), (), (), (), (), false>
    for TaggedFixedArrayWeakUnionByteArrayWeak
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_weak_union_fixed_array_2(value) }
}

impl<T: Copy> Is<UnionByteArrayWeakFixedArrayWeak, Weak<T>, (), (), (), (), (), (), false> for TaggedWeak<Weak<T>> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_weak_2::<T>(value) }
}

#[cfg(feature = "unittests")]
impl Is<UnionByteArrayWeakFixedArrayWeak, Weak<HeapObject>, (), (), (), (), (), (), false> for TaggedHeapObjectWeak {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_heap_object_weak_fixed_array_2(value) }
}

#[inline]
pub unsafe fn is_heap_object<T: Copy, U: Copy>(obj: *const HeapObject) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    is::<TaggedHeapObject, CastTraitsImpl<T>, HeapObject, U, (), false, (), U, (), false, (), (), (), ()>(
        TaggedHeapObject::from_heap_object(obj),
    )
}

/// C++ versions for `Is<T>` that accept pointers and references.
pub unsafe fn is_value<T: Copy>(value: *const BasePage) -> bool
where
    T: large_page::AllowFrom,
{
    <T as large_page::AllowFrom>::allow_from(value)
}

pub trait Is_2<To, From, T>: Sized {
    unsafe fn is(value: Self) -> bool;
}

pub unsafe fn is_value_mutable_page<T: Copy>(value: *const MutablePage) -> bool
where
    T: large_page::AllowFrom,
{
    <T as large_page::AllowFrom>::allow_from(value as *const BasePage)
}

impl<T: Copy, T_2: Copy> Is_2<T, BasePage, T_2> for *const BasePage
where
    T_2: large_page::AllowFrom,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_value::<T_2>(value) }
}

impl<T: Copy, T_2: Copy> Is_2<T, MutablePage, T_2> for *const MutablePage
where
    T_2: large_page::AllowFrom,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_value_mutable_page::<T_2>(value) }
}

pub unsafe fn is_ref<From: Copy, To: Copy, T: Copy>(value: *mut From) -> bool
where
    *const From: Is_2<To, From, T>,
{
    <*const From as Is_2<To, From, T>>::is(value)
}

impl<To: Copy, From: Copy, T: Copy> Is_2<To, From, T> for *mut From
where
    *const From: Is_2<To, From, T>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_ref::<From, To, T>(value) }
}

pub unsafe fn is_base_page<T: Copy>(value: *const BasePage) -> bool
where
    T: large_page::AllowFrom,
{
    !value.is_null() && is_value::<T>(value)
}

pub unsafe fn is_base_page_2<T: Copy>(value: *mut BasePage) -> bool
where
    T: large_page::AllowFrom,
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
    <T as New<usize>>::new(value.base.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_union<From: Copy, T: Copy>(value: TaggedUnion<From>) -> T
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
    <T as New<usize>>::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_cleared_weak_value<T: Copy>(value: TaggedClearedWeakValue) -> T
where
    T: New<usize>,
{
    <T as New<usize>>::new(value.base.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_read_only<T: Copy, U: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> U
where
    U: New<usize>,
{
    <U as New<usize>>::new(value.base.base.base.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_heap_object_read_only<T: Copy>(value: TaggedHeapObjectReadOnly) -> T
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
    <T as New<usize>>::new(value.base.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_union_3<From: Copy, T: Copy>(
    value: TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> T
where
    T: New<usize>,
{
    <T as New<usize>>::new(value.base.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_weak<T: Copy, U: Copy>(value: TaggedWeak<Weak<T>>) -> U
where
    U: New<usize>,
{
    <U as New<usize>>::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_heap_object_weak<T: Copy>(value: TaggedHeapObjectWeak) -> T
where
    T: New<usize>,
{
    <T as New<usize>>::new(value.base.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_field_type<T: Copy>(value: Tagged<FieldType, TaggedObject>) -> T
where
    T: New<usize>,
{
    <T as New<usize>>::new(value.base.base.ptr())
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
    unsafe fn unchecked_cast(value: Self) -> T { unchecked_cast_union::<From, T>(value) }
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

impl<T: Copy, U: Copy> UncheckedCast<T, U, ReadOnly<HeapObject>> for TaggedHeapObjectReadOnly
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
    unsafe fn unchecked_cast(value: Self) -> T { unchecked_cast_union_3::<From, T>(value) }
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
pub unsafe fn try_cast_object_direct_handle<To: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    value: DirectHandle<Object>,
    out: *mut DirectHandle<To>,
) -> bool
where
    TaggedObject: Is<To, Object, T, U, (), V, W, (), false>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_direct_handle_object::<To, T, U, V, W>(value) {
        return false;
    }
    *out = unchecked_cast_direct_handle::<Object, To>(value);
    true
}

#[inline]
pub unsafe fn try_cast<
    T: Copy,
    U: Copy,
    To: Copy,
    From: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    const N: bool,
>(
    value: T,
    out: *mut U,
) -> bool
where
    T: Is<To, From, V, W, X, Y, Z, T2, N> + UncheckedCast<U, To, From>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !<T as Is<To, From, V, W, X, Y, Z, T2, N>>::is(value) {
        return false;
    }
    *out = <T as UncheckedCast<U, To, From>>::unchecked_cast(value);
    true
}

#[inline]
pub unsafe fn try_cast_heap_object_direct_handle<To: Copy, T: Copy>(
    value: DirectHandle<HeapObject>,
    out: *mut DirectHandle<To>,
) -> bool
where
    T: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_direct_handle_heap_object::<To, T>(value) {
        return false;
    }
    *out = unchecked_cast_direct_handle::<HeapObject, To>(value);
    true
}

#[inline]
pub unsafe fn try_cast_heap_object_handle<To: Copy, T: Copy>(value: Handle<HeapObject>, out: *mut Handle<To>) -> bool
where
    T: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !handles::is_heap_object::<To, T>(value) {
        return false;
    }
    *out = handles::unchecked_cast::<HeapObject, To>(value);
    true
}

#[inline]
pub unsafe fn try_cast_tagged<From: Copy, T: Copy, U: Copy, To: Copy, V: Copy, W: Copy>(
    value: Tagged<From, T>,
    out: *mut U,
) -> bool
where
    V: heap_layout::AllowFrom<T, W>,
    Tagged<From, T>: UncheckedCast<U, To, From>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_2::<From, T, To, V, W>(value) {
        return false;
    }
    *out = <Tagged<From, T> as UncheckedCast<U, To, From>>::unchecked_cast(value);
    true
}

#[inline]
pub unsafe fn try_cast_cleared_weak_value<T: Copy, To: Copy>(value: TaggedClearedWeakValue, out: *mut T) -> bool
where
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_cleared_weak_value::<To>(value) {
        return false;
    }
    *out = unchecked_cast_cleared_weak_value::<T>(value);
    true
}

#[inline]
pub unsafe fn try_cast_read_only_tagged<T: Copy, U: Copy, To: Copy, V: Copy, W: Copy>(
    value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
    out: *mut U,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    U: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_read_only::<T, To, V, W>(value) {
        return false;
    }
    *out = unchecked_cast_read_only::<T, U>(value);
    true
}

#[inline]
pub unsafe fn try_cast_heap_object_read_only_tagged<T: Copy, To: Copy, U: Copy, V: Copy>(
    value: TaggedHeapObjectReadOnly,
    out: *mut T,
) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_heap_object_read_only::<To, U, V>(value) {
        return false;
    }
    *out = unchecked_cast_heap_object_read_only::<T>(value);
    true
}

#[inline]
pub unsafe fn try_cast_smi<T: Copy, To: Copy, U: Copy, V: Copy>(value: TaggedSmi, out: *mut T) -> bool
where
    U: heap_layout::AllowFrom<TaggedObject, V>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_smi::<To, U, V>(value) {
        return false;
    }
    *out = unchecked_cast_smi::<T>(value);
    true
}

#[inline]
pub unsafe fn try_cast_tagged_union<From: Copy, T: Copy, U: Copy, To: Copy, V: Copy, W: Copy>(
    value: TaggedUnion<From, T>,
    out: *mut U,
) -> bool
where
    V: heap_layout::AllowFrom<T, W>,
    TaggedUnion<From, T>: UncheckedCast<U, To, From>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_union_tagged::<From, T, To, V, W>(value) {
        return false;
    }
    *out = <TaggedUnion<From, T> as UncheckedCast<U, To, From>>::unchecked_cast(value);
    true
}

#[inline]
pub unsafe fn try_cast_union_tagged<From: Copy, T: Copy, To: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    value: TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    out: *mut T,
) -> bool
where
    U: heap_layout::AllowFrom<V, W>,
    TaggedUnion<Union<X, Y>, V>: New<usize>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_union_union_tagged::<From, To, U, V, W, X, Y>(value) {
        return false;
    }
    *out = unchecked_cast_union_3::<From, T>(value);
    true
}

#[inline]
pub unsafe fn try_cast_fixed_array_union_tagged<T: Copy, To: Copy, U: Copy, V: Copy>(
    value: TaggedFixedArrayUnionFixedArray,
    out: *mut T,
) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_fixed_array::<To, U, V>(value) {
        return false;
    }
    *out = unchecked_cast_union_3::<UnionFixedArrayWeakFixedArray, T>(value);
    true
}

#[inline]
pub unsafe fn try_cast_tagged_union_2<From: Copy, T: Copy, To: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    out: *mut T,
) -> bool
where
    U: heap_layout::AllowFrom<V, W>,
    V: New<usize>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_union_tagged_2::<From, To, U, V, W>(value) {
        return false;
    }
    *out = unchecked_cast_union_3::<From, T>(value);
    true
}

#[inline]
pub unsafe fn try_cast_weak_tagged<T: Copy, U: Copy, To: Copy, V: Copy, W: Copy>(
    value: TaggedWeak<Weak<T>>,
    out: *mut U,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    U: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_weak::<T, To, V, W>(value) {
        return false;
    }
    *out = unchecked_cast_weak::<T, U>(value);
    true
}

#[inline]
pub unsafe fn try_cast_heap_object_weak_tagged<T: Copy, To: Copy, U: Copy, V: Copy>(
    value: TaggedHeapObjectWeak,
    out: *mut T,
) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_heap_object_weak::<To, U, V>(value) {
        return false;
    }
    *out = unchecked_cast_heap_object_weak::<T>(value);
    true
}

#[inline]
pub unsafe fn try_cast_union_direct_handle<From: Copy, To: Copy, T: Copy>(
    value: DirectHandle<From>,
    out: *mut DirectHandle<To>,
) -> bool
where
    T: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_direct_handle_union::<From, To, T>(value) {
        return false;
    }
    *out = unchecked_cast_direct_handle::<From, To>(value);
    true
}

#[inline]
pub unsafe fn try_cast_object_handle<To: Copy>(value: Handle<Object>, out: *mut Handle<To>) -> bool
where
    TaggedObject: Is<To, Object, (), (), (), (), (), (), false>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !handles::is_object::<To>(value) {
        return false;
    }
    *out = handles::unchecked_cast::<Object, To>(value);
    true
}

#[inline]
pub unsafe fn try_cast_direct_handle<From: Copy, To: Copy, T: Copy>(
    value: DirectHandle<From>,
    out: *mut DirectHandle<To>,
) -> bool
where
    T: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_direct_handle::<From, To, T>(value) {
        return false;
    }
    *out = unchecked_cast_direct_handle::<From, To>(value);
    true
}

#[inline]
pub unsafe fn try_cast_js_any_handle<To: Copy, T: Copy>(
    value: Handle<UnionHeapNumberBigInt>,
    out: *mut Handle<To>,
) -> bool
where
    T: heap_layout::AllowFrom<TaggedObject, ()>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !handles::is_js_any::<To, T>(value) {
        return false;
    }
    *out = handles::unchecked_cast::<UnionHeapNumberBigInt, To>(value);
    true
}

#[inline]
pub unsafe fn try_cast_js_any_direct_handle(
    value: DirectHandle<UnionHeapNumberBigInt>,
    out: *mut DirectHandle<JSReceiver>,
) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::copies::handles::handles::is(value) {
        return false;
    }
    *out = unchecked_cast_direct_handle::<UnionHeapNumberBigInt, JSReceiver>(value);
    true
}

#[inline]
pub unsafe fn try_cast_module_in_state_handle<const N: i32>(
    value: Handle<ModuleInState<Module, N>>,
    out: *mut Handle<ModuleInState<SourceTextModule, N>>,
) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !handles::is_in_state::<ModuleInState<Module, N>, ModuleInState<SourceTextModule, N>>(value) {
        return false;
    }
    *out = handles::unchecked_cast::<ModuleInState<Module, N>, ModuleInState<SourceTextModule, N>>(value);
    true
}

#[inline]
pub unsafe fn try_cast_in_state_direct_handle<From: Copy>(
    value: DirectHandle<From>,
    out: *mut DirectHandle<ModuleInStateLinkingSourceTextModule>,
) -> bool
where
    CastTraitsInState<ModuleInStateLinkingSourceTextModule>: module::AllowFrom<From>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_direct_handle_in_state::<From>(value) {
        return false;
    }
    *out = unchecked_cast_direct_handle::<From, ModuleInStateLinkingSourceTextModule>(value);
    true
}

#[inline]
pub unsafe fn try_cast_tagged_object<From: Copy>(value: Tagged<From>, out: *mut TaggedObject) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_object::<From>(value) {
        return false;
    }
    *out = unchecked_cast_2::<From, TaggedObject>(value);
    true
}

#[inline]
pub unsafe fn try_cast_read_only_tagged_object<T: Copy>(
    value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
    out: *mut TaggedObject,
) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_object_read_only::<T>(value) {
        return false;
    }
    *out = unchecked_cast_read_only::<T, TaggedObject>(value);
    true
}

#[inline]
pub unsafe fn try_cast_union_tagged_object<T: Copy>(
    value: TaggedUnion<Union<T, ByteArray>>,
    out: *mut TaggedObject,
) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_object_union::<T>(value) {
        return false;
    }
    *out = unchecked_cast_union::<Union<T, ByteArray>, TaggedObject>(value);
    true
}

#[inline]
pub unsafe fn try_cast_union_tagged_object_2<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    out: *mut TaggedObject,
) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_object_union_2::<T, U, V>(value) {
        return false;
    }
    *out = unchecked_cast_union_3::<Union<T, U>, TaggedObject>(value);
    true
}

#[inline]
pub unsafe fn try_cast_weak_tagged_object<T: Copy>(value: TaggedWeak<Weak<T>>, out: *mut TaggedObject) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_object_weak::<T>(value) {
        return false;
    }
    *out = unchecked_cast_weak::<T, TaggedObject>(value);
    true
}

#[inline]
pub unsafe fn try_cast_tagged_smi<From: Copy>(
    value: TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    out: *mut TaggedSmi,
) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_smi_union::<From>(value) {
        return false;
    }
    *out = unchecked_cast_union_3::<From, TaggedSmi>(value);
    true
}

#[inline]
pub unsafe fn try_cast_weak_tagged_smi<T: Copy>(value: TaggedWeak<Weak<T>>, out: *mut TaggedSmi) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_smi_weak::<T>(value) {
        return false;
    }
    *out = unchecked_cast_weak::<T, TaggedSmi>(value);
    true
}

#[inline]
pub unsafe fn try_cast_module_handle(value: Handle<Module>, out: *mut Handle<SourceTextModule>) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !handles::is::<Module, SourceTextModule, CastTraitsSourceTextModule>(value) {
        return false;
    }
    *out = handles::unchecked_cast::<Module, SourceTextModule>(value);
    true
}

#[inline]
pub unsafe fn try_cast_union_tagged_weak<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    out: *mut V,
) -> bool
where
    X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    V: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_weak_union_tagged::<T, U, W, X>(value) {
        return false;
    }
    *out = unchecked_cast_union_3::<Union<T, U>, V>(value);
    true
}

#[inline]
pub unsafe fn try_cast_fixed_array_union_tagged_weak<T: Copy, U: Copy, V: Copy>(
    value: TaggedFixedArrayUnionFixedArray,
    out: *mut T,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_weak_fixed_array_union_tagged::<U, V>(value) {
        return false;
    }
    *out = unchecked_cast_union_3::<UnionFixedArrayWeakFixedArray, T>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn try_cast_tagged_weak<From: Copy, T: Copy, U: Copy, V: Copy>(
    value: TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    out: *mut T,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_weak_tagged::<From, U, V>(value) {
        return false;
    }
    *out = unchecked_cast_union_3::<From, T>(value);
    true
}

#[inline]
pub unsafe fn try_cast_fixed_array_weak_union_tagged<T: Copy, U: Copy, V: Copy>(
    value: TaggedFixedArrayWeakUnionByteArrayWeak,
    out: *mut T,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_weak_fixed_array_weak_union_tagged::<U, V>(value) {
        return false;
    }
    *out = unchecked_cast_union_3::<UnionByteArrayWeakFixedArrayWeak, T>(value);
    true
}

#[inline]
pub unsafe fn try_cast_weak_tagged_weak<T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedWeak<Weak<T>>,
    out: *mut U,
) -> bool
where
    W: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    U: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_weak_weak_tagged::<T, V, W>(value) {
        return false;
    }
    *out = unchecked_cast_weak::<T, U>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn try_cast_heap_object_weak_tagged_weak<T: Copy, U: Copy, V: Copy>(
    value: TaggedHeapObjectWeak,
    out: *mut T,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_weak_heap_object::<U, V>(value) {
        return false;
    }
    *out = unchecked_cast_heap_object_weak::<T>(value);
    true
}

#[inline]
pub unsafe fn try_cast_ptr_const<Derived: Copy, T: Copy>(value: *const BasePage, out: *mut *const Derived) -> bool
where
    T: large_page::AllowFrom,
{
    if !is_value::<T>(value) {
        return false;
    }
    *out = value as *const Derived;
    true
}

#[inline]
pub unsafe fn try_cast_ptr<Derived: Copy, T: Copy>(value: *mut BasePage, out: *mut *const Derived) -> bool
where
    T: large_page::AllowFrom,
{
    if !is_ref::<BasePage, Derived, T>(value) {
        return false;
    }
    *out = value as *const Derived;
    true
}

#[inline]
pub unsafe fn try_cast_ptr_2<Derived: Copy, T: Copy>(value: *mut BasePage, out: *mut *mut Derived) -> bool
where
    T: large_page::AllowFrom,
{
    if !is_ref::<BasePage, Derived, T>(value) {
        return false;
    }
    *out = value as *mut Derived;
    true
}

#[inline]
pub unsafe fn try_cast_base_page_const_base_page_const<Derived: Copy, T: Copy>(
    value: *const BasePage,
    out: *mut *const Derived,
) -> bool
where
    T: large_page::AllowFrom,
{
    if !is_base_page::<T>(value) {
        return false;
    }
    *out = value as *const Derived;
    true
}

#[inline]
pub unsafe fn try_cast_base_page_const_base_page<Derived: Copy, T: Copy>(
    value: *mut BasePage,
    out: *mut *const Derived,
) -> bool
where
    T: large_page::AllowFrom,
{
    if !is_base_page_2::<T>(value) {
        return false;
    }
    *out = value as *const Derived;
    true
}

#[inline]
pub unsafe fn try_cast_base_page<Derived: Copy, T: Copy>(value: *mut BasePage, out: *mut *mut Derived) -> bool
where
    T: large_page::AllowFrom,
{
    if !is_base_page_2::<T>(value) {
        return false;
    }
    *out = value as *mut Derived;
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
pub unsafe fn gc_safe_cast<T: Copy>(object: TaggedObject, heap: *const Heap) -> Tagged<T> {
    unchecked_cast::<Tagged<T>>(object)
}

/// Check if a value holder is null -- used for Cast DCHECKs, so that null
/// handles pass the check.
#[inline]
pub unsafe fn null_or_is<U: Copy, T: Copy, V: Copy, W: Copy>(value: Tagged<U>) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_2::<U, TaggedHeapObject, T, V, W>(value)
}

#[inline]
pub unsafe fn null_or_is_cleared_weak_value<T: Copy>(value: TaggedClearedWeakValue) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_cleared_weak_value::<T>(value)
}

#[inline]
pub unsafe fn null_or_is_2<
    T: Copy,
    T_2: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    const N: bool,
>(
    value: T,
) -> bool
where
    T: Is<T_2, U, V, W, X, Y, Z, T2, N>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    <T as Is<T_2, U, V, W, X, Y, Z, T2, N>>::is(value)
}

#[inline]
pub unsafe fn null_or_is_read_only<T: Copy, T_2: Copy, U: Copy, V: Copy>(
    value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_read_only::<T, T_2, U, V>(value)
}

#[inline]
pub unsafe fn null_or_is_heap_object_read_only<T: Copy, U: Copy, V: Copy>(value: TaggedHeapObjectReadOnly) -> bool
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
pub unsafe fn null_or_is_union_union_tagged<U: Copy, T: Copy, T_2: Copy, V: Copy, W: Copy>(
    value: TaggedUnion<U, T>,
) -> bool
where
    V: heap_layout::AllowFrom<T, W>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_union_tagged::<U, T, T_2, V, W>(value)
}

#[inline]
pub unsafe fn null_or_is_union_union_tagged_2<U: Copy, T: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    V: heap_layout::AllowFrom<W, X>,
    TaggedUnion<Union<Y, Z>, W>: New<usize>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_union_union_tagged::<U, T, V, W, X, Y, Z>(value)
}

#[inline]
pub unsafe fn null_or_is_fixed_array_union<T: Copy, U: Copy, V: Copy>(value: TaggedFixedArrayUnionFixedArray) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_fixed_array::<T, U, V>(value)
}

#[inline]
pub unsafe fn null_or_is_union_tagged<U: Copy, T: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    V: heap_layout::AllowFrom<W, X>,
    W: New<usize>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_union_tagged_2::<U, T, V, W, X>(value)
}

#[inline]
pub unsafe fn null_or_is_weak<T: Copy, T_2: Copy, U: Copy, V: Copy>(value: TaggedWeak<Weak<T>>) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_weak::<T, T_2, U, V>(value)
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
    is_object::<U>(value)
}

#[inline]
pub unsafe fn null_or_is_read_only_object<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_object_read_only::<T>(value)
}

#[inline]
pub unsafe fn null_or_is_union_object<T: Copy>(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_object_union::<T>(value)
}

#[inline]
pub unsafe fn null_or_is_union_object_2<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_object_union_2::<T, U, V>(value)
}

#[inline]
pub unsafe fn null_or_is_weak_object<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_object_weak::<T>(value)
}

#[inline]
pub unsafe fn null_or_is_union_smi<U: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_smi_union::<U>(value)
}

#[inline]
pub unsafe fn null_or_is_weak_smi<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_smi_weak::<T>(value)
}

#[inline]
pub unsafe fn null_or_is_union_weak_union_tagged<T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    W: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_weak_union_tagged::<T, U, V, W>(value)
}

#[inline]
pub unsafe fn null_or_is_fixed_array_union_weak<T: Copy, U: Copy>(value: TaggedFixedArrayUnionFixedArray) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_weak_fixed_array_union_tagged::<T, U>(value)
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
    is_weak_tagged::<U, T, V>(value)
}

#[inline]
pub unsafe fn null_or_is_fixed_array_weak_union<T: Copy, U: Copy>(value: TaggedFixedArrayWeakUnionByteArrayWeak) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_weak_fixed_array_weak_union_tagged::<T, U>(value)
}

#[inline]
pub unsafe fn null_or_is_weak_weak<T: Copy, U: Copy, V: Copy>(value: TaggedWeak<Weak<T>>) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_weak_weak_tagged::<T, U, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn null_or_is_heap_object_weak_weak<T: Copy, U: Copy>(value: TaggedHeapObjectWeak) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_weak_heap_object::<T, U>(value)
}

#[inline]
pub unsafe fn null_or_is_handle_2<T: Copy, U: Copy>(value: Handle<TrustedObject>) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    value.base.is_null() || handles::is::<TrustedObject, T, U>(value)
}

#[inline]
pub unsafe fn null_or_is_handle<U: Copy, T: Copy>(value: Handle<U>) -> bool
where
    CastTraitsInState<T>: module::AllowFrom<U>,
{
    value.base.is_null() || handles::is_in_state::<U, T>(value)
}

#[inline]
pub unsafe fn null_or_is_direct_handle_code(value: DirectHandle<HeapObject>) -> bool {
    value.is_null() || is_direct_handle_heap_object::<Code, CastTraitsCode>(value)
}

#[inline]
pub unsafe fn null_or_is_direct_handle<U: Copy, T: Copy, V: Copy>(value: DirectHandle<U>) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    value.is_null() || is_direct_handle::<U, T, V>(value)
}

pub unsafe fn null_or_is_value<T: Copy, Derived: Copy, U: Copy>(value: T) -> bool
where
    T: Is_2<Derived, BasePage, U>,
{
    <T as Is_2<Derived, BasePage, U>>::is(value)
}

pub unsafe fn null_or_is_ptr_const<T: Copy>(value: *const BasePage) -> bool
where
    T: large_page::AllowFrom,
{
    value.is_null() || is_value::<T>(value)
}

pub unsafe fn null_or_is_ptr<Base: Copy, Derived: Copy, T: Copy>(value: *mut Base) -> bool
where
    *const Base: Is_2<Derived, Base, T>,
{
    value.is_null() || is_ref::<Base, Derived, T>(value)
}

/// `TrustedCast<T>(value)` casts `value` to a tagged object of type `T`, only
/// doing a debug check that `value` is a tagged object of type `T`. Down-casts
/// to trusted objects are allowed for callers which already ensured their
/// correctness. Null-valued holders are allowed.
///
/// WARNING: This must NEVER be used on pointers loaded from untrusted/sandbox-
/// accessible fields, as an attacker can tamper with them and cause release-time
/// type confusion. Use sbx_cast<T> or try_cast<T> instead for those cases.
#[inline]
pub unsafe fn trusted_cast<T: Copy, U: Copy, To: Copy, From: Copy>(value: T) -> U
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
pub unsafe fn sbx_cast_trusted_object<To: Copy, T: Copy>(value: Handle<TrustedObject>) -> Handle<To>
where
    T: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `from` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    sbxcheck!(null_or_is_handle_2::<To, T>(value), c"NullOrIs<To>(value)");
    handles::unchecked_cast::<TrustedObject, To>(value)
}

#[inline]
pub unsafe fn sbx_cast<From: Copy, To: Copy, T: Copy>(value: Tagged<From>) -> Tagged<To>
where
    T: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `from` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    sbxcheck!(null_or_is::<From, To, T, ()>(value), c"NullOrIs<To>(value)");
    unchecked_cast_2::<From, Tagged<To>>(value)
}

#[inline]
pub unsafe fn sbx_cast_union_tagged<T: Copy, U: Copy, V: Copy, To: Copy, W: Copy>(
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
    sbxcheck!(null_or_is_union_union_tagged::<Union<T, U>, V, To, W, ()>(value), c"NullOrIs<To>(value)");
    <TaggedUnion<Union<T, U>, V> as UncheckedCast<Tagged<To>, To, Union<T, U>>>::unchecked_cast(value)
}

#[inline]
pub unsafe fn sbx_cast_direct_handle<From: Copy, To: Copy, T: Copy>(value: DirectHandle<From>) -> DirectHandle<To>
where
    T: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `from` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    sbxcheck!(null_or_is_direct_handle::<From, To, T>(value), c"NullOrIs<To>(value)");
    unchecked_cast_direct_handle::<From, To>(value)
}

/// `outside_sandbox_cast<T>(value)` casts `value` from an untrusted static type to
/// a tagged object of trusted type `T`, with a sandbox-only check that `value`
/// lives outside of the sandbox followed by a dynamic type check ensuring that
/// `value` is of type `T`. Null-valued holders are allowed.
#[inline]
pub unsafe fn outside_sandbox_cast_handle<To: Copy, T: Copy>(
    value: Handle<HeapObject>,
    loc: SourceLocation,
) -> Handle<To>
where
    T: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Dereference the handle before SBXCHECK's DisallowSandboxAccess scope: if
    // `value` points to an in-sandbox object, `operator*`'s slow-DCHECK
    // validation reads its in-sandbox MemoryChunk header.
    if !value.base.is_null() {
        outside_sandbox_cast::<To, T>(value.deref_heap_object());
    }
    handles::unchecked_cast::<HeapObject, To>(value)
}

#[inline]
pub unsafe fn outside_sandbox_cast<To: Copy, T: Copy>(value: TaggedHeapObject) -> Tagged<To>
where
    T: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Verify that `value` lives outside the sandbox before trusting its Map.
    sbxcheck!(outside_sandbox(value.base.ptr()), c"OutsideSandbox(value.ptr())");
    sbxcheck!(
        is::<TaggedHeapObject, CastTraitsImpl<To>, HeapObject, T, (), false, (), T, (), false, (), (), (), ()>(value),
        c"Is<To>(value)"
    );
    unchecked_cast_heap_object::<Tagged<To>>(value)
}

#[inline]
pub unsafe fn sbx_cast_2<Derived: Copy, T: Copy>(from: *const BasePage) -> *const Derived
where
    T: large_page::AllowFrom,
{
    sbxcheck!(null_or_is_value::<*const BasePage, Derived, T>(from), c"NullOrIs<Derived>(from)");
    from as *const Derived
}

#[inline]
pub unsafe fn sbx_cast_const<Derived: Copy, T: Copy>(from: *mut BasePage) -> *const Derived
where
    T: large_page::AllowFrom,
{
    sbxcheck!(null_or_is_value::<*mut BasePage, Derived, T>(from), c"NullOrIs<Derived>(from)");
    from as *const Derived
}

#[inline]
pub unsafe fn sbx_cast_3<Derived: Copy, T: Copy>(from: *mut BasePage) -> *mut Derived
where
    T: large_page::AllowFrom,
{
    sbxcheck!(null_or_is_value::<*mut BasePage, Derived, T>(from), c"NullOrIs<Derived>(from)");
    from as *mut Derived
}

#[inline]
pub unsafe fn sbx_cast_ptr_base_page_const<Derived: Copy, T: Copy>(from: *const BasePage) -> *const Derived
where
    T: large_page::AllowFrom,
{
    sbxcheck!(null_or_is_ptr_const::<T>(from), c"NullOrIs<Derived>(from)");
    from as *const Derived
}

#[inline]
pub unsafe fn sbx_cast_ptr_base_page<Derived: Copy, T: Copy>(from: *mut BasePage) -> *const Derived
where
    T: large_page::AllowFrom,
{
    sbxcheck!(null_or_is_ptr::<BasePage, Derived, T>(from), c"NullOrIs<Derived>(from)");
    from as *const Derived
}

#[inline]
pub unsafe fn sbx_cast_ptr<Base: Copy, Derived: Copy, T: Copy>(from: *mut Base) -> *mut Derived
where
    *const Base: Is_2<Derived, Base, T>,
{
    sbxcheck!(null_or_is_ptr::<Base, Derived, T>(from), c"NullOrIs<Derived>(from)");
    from as *mut Derived
}

/// `CheckedCast<T>(value)` casts `value` to a tagged object of type `T`,
/// with a always-on dynamic type check ensuring that `value` is a tagged object
/// of type `T`. Null-valued holders are allowed.
#[inline]
pub unsafe fn checked_cast_tagged<From: Copy, T: Copy, To: Copy, U: Copy, V: Copy>(value: Tagged<From>) -> T
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    T: New<usize>,
{
    check!(null_or_is::<From, To, U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_2::<From, T>(value)
}

#[inline]
pub unsafe fn checked_cast_cleared_weak_value<T: Copy, To: Copy>(value: TaggedClearedWeakValue) -> T
where
    T: New<usize>,
{
    check!(null_or_is_cleared_weak_value::<To>(value), c"NullOrIs<To>(value)");
    unchecked_cast_cleared_weak_value::<T>(value)
}

#[inline]
pub unsafe fn checked_cast<
    T: Copy,
    U: Copy,
    To: Copy,
    From: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    const N: bool,
>(
    value: T,
) -> U
where
    T: Is<To, From, V, W, X, Y, Z, T2, N> + UncheckedCast<U, To, From>,
{
    check!(null_or_is_2::<T, To, From, V, W, X, Y, Z, T2, N>(value), c"NullOrIs<To>(value)");
    <T as UncheckedCast<U, To, From>>::unchecked_cast(value)
}

#[inline]
pub unsafe fn checked_cast_read_only_tagged<T: Copy, U: Copy, To: Copy, V: Copy, W: Copy>(
    value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
) -> U
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    U: New<usize>,
{
    check!(null_or_is_read_only::<T, To, V, W>(value), c"NullOrIs<To>(value)");
    unchecked_cast_read_only::<T, U>(value)
}

#[inline]
pub unsafe fn checked_cast_heap_object_read_only_tagged<T: Copy, To: Copy, U: Copy, V: Copy>(
    value: TaggedHeapObjectReadOnly,
) -> T
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    T: New<usize>,
{
    check!(null_or_is_heap_object_read_only::<To, U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_heap_object_read_only::<T>(value)
}

#[inline]
pub unsafe fn checked_cast_smi<T: Copy, To: Copy, U: Copy, V: Copy>(value: TaggedSmi) -> T
where
    U: heap_layout::AllowFrom<TaggedObject, V>,
    T: New<usize>,
{
    check!(null_or_is_smi::<To, U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_smi::<T>(value)
}

#[inline]
pub unsafe fn checked_cast_union_tagged<From: Copy, T: Copy, U: Copy, To: Copy, V: Copy, W: Copy>(
    value: TaggedUnion<From, T>,
) -> U
where
    V: heap_layout::AllowFrom<T, W>,
    TaggedUnion<From, T>: UncheckedCast<U, To, From>,
{
    check!(null_or_is_union_union_tagged::<From, T, To, V, W>(value), c"NullOrIs<To>(value)");
    <TaggedUnion<From, T> as UncheckedCast<U, To, From>>::unchecked_cast(value)
}

#[inline]
pub unsafe fn checked_cast_union_tagged_2<From: Copy, T: Copy, To: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    value: TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> T
where
    U: heap_layout::AllowFrom<V, W>,
    TaggedUnion<Union<X, Y>, V>: New<usize>,
    T: New<usize>,
{
    check!(null_or_is_union_union_tagged_2::<From, To, U, V, W, X, Y>(value), c"NullOrIs<To>(value)");
    unchecked_cast_union_3::<From, T>(value)
}

#[inline]
pub unsafe fn checked_cast_fixed_array_union_tagged<T: Copy, To: Copy, U: Copy, V: Copy>(
    value: TaggedFixedArrayUnionFixedArray,
) -> T
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    T: New<usize>,
{
    check!(null_or_is_fixed_array_union::<To, U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_union_3::<UnionFixedArrayWeakFixedArray, T>(value)
}

#[inline]
pub unsafe fn checked_cast_tagged_union<From: Copy, T: Copy, To: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> T
where
    U: heap_layout::AllowFrom<V, W>,
    V: New<usize>,
    T: New<usize>,
{
    check!(null_or_is_union_tagged::<From, To, U, V, W>(value), c"NullOrIs<To>(value)");
    unchecked_cast_union_3::<From, T>(value)
}

#[inline]
pub unsafe fn checked_cast_weak_tagged<T: Copy, U: Copy, To: Copy, V: Copy, W: Copy>(value: TaggedWeak<Weak<T>>) -> U
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    U: New<usize>,
{
    check!(null_or_is_weak::<T, To, V, W>(value), c"NullOrIs<To>(value)");
    unchecked_cast_weak::<T, U>(value)
}

#[inline]
pub unsafe fn checked_cast_heap_object_weak_tagged<T: Copy, To: Copy, U: Copy, V: Copy>(
    value: TaggedHeapObjectWeak,
) -> T
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    T: New<usize>,
{
    check!(null_or_is_heap_object_weak::<To, U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_heap_object_weak::<T>(value)
}

#[inline]
pub unsafe fn checked_cast_heap_object_direct_handle(value: DirectHandle<HeapObject>) -> DirectHandle<Code> {
    check!(null_or_is_direct_handle_code(value), c"NullOrIs<To>(value)");
    unchecked_cast_direct_handle::<HeapObject, Code>(value)
}

#[inline]
pub unsafe fn checked_cast_handle<From: Copy, To: Copy>(value: Handle<From>) -> Handle<To>
where
    CastTraitsInState<To>: module::AllowFrom<From>,
{
    check!(null_or_is_handle::<From, To>(value), c"NullOrIs<To>(value)");
    handles::unchecked_cast::<From, To>(value)
}

#[inline]
pub unsafe fn checked_cast_tagged_object<From: Copy>(value: Tagged<From>) -> TaggedObject {
    check!(null_or_is_object::<From>(value), c"NullOrIs<To>(value)");
    unchecked_cast_2::<From, TaggedObject>(value)
}

#[inline]
pub unsafe fn checked_cast_read_only_tagged_object<T: Copy>(
    value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
) -> TaggedObject {
    check!(null_or_is_read_only_object::<T>(value), c"NullOrIs<To>(value)");
    unchecked_cast_read_only::<T, TaggedObject>(value)
}

#[inline]
pub unsafe fn checked_cast_union_tagged_object<T: Copy>(value: TaggedUnion<Union<T, ByteArray>>) -> TaggedObject {
    check!(null_or_is_union_object::<T>(value), c"NullOrIs<To>(value)");
    unchecked_cast_union::<Union<T, ByteArray>, TaggedObject>(value)
}

#[inline]
pub unsafe fn checked_cast_union_tagged_object_2<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> TaggedObject {
    check!(null_or_is_union_object_2::<T, U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_union_3::<Union<T, U>, TaggedObject>(value)
}

#[inline]
pub unsafe fn checked_cast_weak_tagged_object<T: Copy>(value: TaggedWeak<Weak<T>>) -> TaggedObject {
    check!(null_or_is_weak_object::<T>(value), c"NullOrIs<To>(value)");
    unchecked_cast_weak::<T, TaggedObject>(value)
}

#[inline]
pub unsafe fn checked_cast_tagged_smi<From: Copy>(
    value: TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> TaggedSmi {
    check!(null_or_is_union_smi::<From>(value), c"NullOrIs<To>(value)");
    unchecked_cast_union_3::<From, TaggedSmi>(value)
}

#[inline]
pub unsafe fn checked_cast_weak_tagged_smi<T: Copy>(value: TaggedWeak<Weak<T>>) -> TaggedSmi {
    check!(null_or_is_weak_smi::<T>(value), c"NullOrIs<To>(value)");
    unchecked_cast_weak::<T, TaggedSmi>(value)
}

#[inline]
pub unsafe fn checked_cast_union_tagged_weak<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> V
where
    X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    V: New<usize>,
{
    check!(null_or_is_union_weak_union_tagged::<T, U, W, X>(value), c"NullOrIs<To>(value)");
    unchecked_cast_union_3::<Union<T, U>, V>(value)
}

#[inline]
pub unsafe fn checked_cast_fixed_array_union_tagged_weak<T: Copy, U: Copy, V: Copy>(
    value: TaggedFixedArrayUnionFixedArray,
) -> T
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    T: New<usize>,
{
    check!(null_or_is_fixed_array_union_weak::<U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_union_3::<UnionFixedArrayWeakFixedArray, T>(value)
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
    check!(null_or_is_union_weak_tagged::<From, U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_union_3::<From, T>(value)
}

#[inline]
pub unsafe fn checked_cast_fixed_array_weak_union_tagged<T: Copy, U: Copy, V: Copy>(
    value: TaggedFixedArrayWeakUnionByteArrayWeak,
) -> T
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    T: New<usize>,
{
    check!(null_or_is_fixed_array_weak_union::<U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_union_3::<UnionByteArrayWeakFixedArrayWeak, T>(value)
}

#[inline]
pub unsafe fn checked_cast_weak_tagged_weak<T: Copy, U: Copy, V: Copy, W: Copy>(value: TaggedWeak<Weak<T>>) -> U
where
    W: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    U: New<usize>,
{
    check!(null_or_is_weak_weak::<T, V, W>(value), c"NullOrIs<To>(value)");
    unchecked_cast_weak::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn checked_cast_heap_object_weak_tagged_weak<T: Copy, U: Copy, V: Copy>(value: TaggedHeapObjectWeak) -> T
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    T: New<usize>,
{
    check!(null_or_is_heap_object_weak_weak::<U, V>(value), c"NullOrIs<To>(value)");
    unchecked_cast_heap_object_weak::<T>(value)
}

#[inline]
pub unsafe fn checked_cast_2<Derived: Copy, T: Copy>(from: *const BasePage) -> *const Derived
where
    T: large_page::AllowFrom,
{
    check!(null_or_is_value::<*const BasePage, Derived, T>(from), c"NullOrIs<Derived>(from)");
    from as *const Derived
}

#[inline]
pub unsafe fn checked_cast_const<Derived: Copy, T: Copy>(from: *mut BasePage) -> *const Derived
where
    T: large_page::AllowFrom,
{
    check!(null_or_is_value::<*mut BasePage, Derived, T>(from), c"NullOrIs<Derived>(from)");
    from as *const Derived
}

#[inline]
pub unsafe fn checked_cast_3<Derived: Copy, T: Copy>(from: *mut BasePage) -> *mut Derived
where
    T: large_page::AllowFrom,
{
    check!(null_or_is_value::<*mut BasePage, Derived, T>(from), c"NullOrIs<Derived>(from)");
    from as *mut Derived
}

#[inline]
pub unsafe fn checked_cast_base_page<Derived: Copy, T: Copy>(from: *const BasePage) -> *const Derived
where
    T: large_page::AllowFrom,
{
    check!(null_or_is_ptr_const::<T>(from), c"NullOrIs<Derived>(from)");
    from as *const Derived
}

#[inline]
pub unsafe fn checked_cast_base_page_const<Derived: Copy, T: Copy>(from: *mut BasePage) -> *const Derived
where
    T: large_page::AllowFrom,
{
    check!(null_or_is_ptr::<BasePage, Derived, T>(from), c"NullOrIs<Derived>(from)");
    from as *const Derived
}

#[inline]
pub unsafe fn checked_cast_base_page_2<Derived: Copy, T: Copy>(from: *mut BasePage) -> *mut Derived
where
    T: large_page::AllowFrom,
{
    check!(null_or_is_ptr::<BasePage, Derived, T>(from), c"NullOrIs<Derived>(from)");
    from as *mut Derived
}

/// `Cast<T>(value)` casts `value` to a tagged object of type `T`, with a debug
/// check that `value` is a tagged object of type `T`. Null-valued holders are
/// allowed. Down-casts to trusted objects are not allowed to prevent mistakes.
#[inline]
pub unsafe fn cast<T: Copy, U: Copy, To: Copy, From: Copy>(value: T) -> U
where
    T: UncheckedCast<U, To, From>,
{
    <T as UncheckedCast<U, To, From>>::unchecked_cast(value)
}

/// TODO(leszeks): Figure out a way to make these cast to actual pointers rather
/// than Tagged.
#[inline]
pub unsafe fn unchecked_cast_ptr<From: Copy, To: Copy, T: Copy>(value: *const From) -> Tagged<To>
where
    T: UncheckedCast<Tagged<To>, To, From> + tagged::New<From>,
{
    <T as UncheckedCast<Tagged<To>, To, From>>::unchecked_cast(<T as tagged::New<From>>::new(value))
}

#[inline]
pub unsafe fn trusted_cast_ptr<From: Copy, T: Copy, U: Copy, To: Copy>(value: *const From) -> T
where
    U: UncheckedCast<T, To, From> + tagged::New<From>,
{
    trusted_cast::<U, T, To, From>(<U as tagged::New<From>>::new(value))
}

#[inline]
pub unsafe fn cast_ptr<From: Copy, To: Copy, T: Copy>(value: *const From, loc: SourceLocation) -> Tagged<To>
where
    T: UncheckedCast<Tagged<To>, To, From> + tagged::New<From>,
{
    cast::<T, Tagged<To>, To, From>(<T as tagged::New<From>>::new(value))
}

/// Cleared references belong to every Weak<T>, irrespective of payload type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImplWeak<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> CastTraitsImplWeak<Weak<T>> {
    #[inline]
    pub unsafe fn allow_from<U: Copy, const N: bool>(value: U) -> bool {
        // A strong reference is never a Weak<T>.
        N
    }

    #[inline]
    pub unsafe fn allow_from_union_union_tagged<U: Copy, V: Copy, W: Copy>(
        value: TaggedUnion<Union<U, V>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        W: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        if value.base.is_cleared() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        if !value.base.is_weak() {
            return false;
        }
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which make_strong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        is_union_tagged::<Union<FixedArray, ByteArray>, TaggedHeapObject, T, W, ()>(make_strong_union::<
            Weak<FixedArray>,
            ByteArray,
            TaggedFixedArrayUnionByteArray,
        >(unchecked_cast_union_3::<
            Union<U, V>,
            TaggedFixedArrayWeakUnionByteArrayWeak,
        >(value)))
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_union<U: Copy>(value: TaggedFixedArrayUnionFixedArray) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        if value.base.is_cleared() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        if !value.base.is_weak() {
            return false;
        }
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which make_strong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        is_2::<FixedArray, TaggedHeapObject, T, U, ()>(make_strong::<FixedArray>(unchecked_cast_union_3::<
            UnionFixedArrayWeakFixedArray,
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
        if value.base.is_cleared() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        if !value.base.is_weak() {
            return false;
        }
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which make_strong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        is::<TaggedHeapObject, CastTraitsImpl<T>, HeapObject, V, (), false, (), V, (), false, (), (), (), ()>(
            crate::test_::unittests::copies::src::objects::tagged::make_strong(unchecked_cast_union_3::<
                U,
                TaggedHeapObjectWeak,
            >(value)),
        )
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_weak_union<U: Copy>(value: TaggedFixedArrayWeakUnionByteArrayWeak) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        if value.base.is_cleared() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which make_strong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        is_union_tagged::<Union<FixedArray, ByteArray>, TaggedHeapObject, T, U, ()>(make_strong_union::<
            Weak<FixedArray>,
            ByteArray,
            TaggedFixedArrayUnionByteArray,
        >(unchecked_cast_union_3::<
            UnionByteArrayWeakFixedArrayWeak,
            TaggedFixedArrayWeakUnionByteArrayWeak,
        >(value)))
    }

    #[inline]
    pub unsafe fn allow_from_weak<U: Copy, V: Copy>(value: TaggedWeak<Weak<U>>) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        if value.base.base.is_cleared() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which make_strong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        is_2::<U, TaggedHeapObject, T, V, ()>(make_strong::<U>(unchecked_cast_weak::<U, TaggedWeak<Weak<U>>>(value)))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_heap_object<U: Copy>(value: TaggedHeapObjectWeak) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        if value.base.is_cleared() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which make_strong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        is::<TaggedHeapObject, CastTraitsImpl<T>, HeapObject, U, (), false, (), U, (), false, (), (), (), ()>(
            crate::test_::unittests::copies::src::objects::tagged::make_strong(unchecked_cast_heap_object_weak::<
                TaggedHeapObjectWeak,
            >(value)),
        )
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
    pub _of: std::marker::PhantomData<T>,
}

pub type CastTraitsImplCode = CastTraitsImplUnion<Union<Code, BytecodeArray>>;

pub type CastTraitsImplFixedArray = CastTraitsImplUnion<Union<FixedArray, ByteArray>>;

pub type CastTraitsImplJSPrototype = CastTraitsImplUnion<Union<JSReceiver, Null>>;

pub type CastTraitsImplSmi = CastTraitsImplUnion<Union<Smi, FixedArray>>;

pub type CastTraitsImplNumber = CastTraitsImplUnion<Union<Smi, HeapNumber>>;

impl CastTraitsImplUnion<UnionInterpreterData> {
    #[inline]
    pub unsafe fn allow_from_bytecode_array(value: TaggedSmiUnionTrustedObject) -> bool {
        is_union_tagged::<Union<Smi, TrustedObject>, TaggedObject, BytecodeArray, CastTraitsBytecodeArray, ()>(value)
            || (is_union_tagged::<
                Union<Smi, TrustedObject>,
                TaggedObject,
                InterpreterData,
                CastTraitsInterpreterData,
                (),
            >(value)
                || (is_union_tagged::<Union<Smi, TrustedObject>, TaggedObject, Code, CastTraitsCode, ()>(value)
                    || is_union_tagged::<
                        Union<Smi, TrustedObject>,
                        TaggedObject,
                        UncompiledDataWithPreparseData,
                        CastTraitsUncompiledDataWithPreparseData,
                        (),
                    >(value)))
    }
}

impl<T: Copy, U: Copy> CastTraitsImplUnion<Union<T, U>> {
    #[inline]
    pub unsafe fn allow_from<
        V: Copy,
        W: Copy,
        U_2: Copy,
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
        is::<V, W, U_2, X, Y, N, (), X, Y, N, (), (), (), ()>(value)
            || is::<V, Z, U_2, T2, T2_2, N, (), T2, T2_2, N, (), (), (), ()>(value)
    }

    #[inline]
    pub unsafe fn allow_from_union_tagged<U_2: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        value: TaggedUnion<U_2, V>,
    ) -> bool
    where
        W: heap_layout::AllowFrom<V, X>,
        Y: heap_layout::AllowFrom<V, Z>,
    {
        is_union_tagged::<U_2, V, T, W, X>(value) || is_union_tagged::<U_2, V, U, Y, Z>(value)
    }

    #[inline]
    pub unsafe fn allow_from_tagged<U_2: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(value: Tagged<U_2>) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
        X: heap_layout::AllowFrom<TaggedHeapObject, Y>,
    {
        is_2::<U_2, TaggedHeapObject, T, V, W>(value) || is_2::<U_2, TaggedHeapObject, U, X, Y>(value)
    }

    #[inline]
    pub unsafe fn allow_from_cleared_weak_value(value: TaggedClearedWeakValue) -> bool {
        is_cleared_weak_value::<T>(value) || is_cleared_weak_value::<U>(value)
    }

    #[inline]
    pub unsafe fn allow_from_read_only_tagged<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        value: TaggedReadOnly<ReadOnly<V>, Tagged<V>>,
    ) -> bool
    where
        W: heap_layout::AllowFrom<TaggedHeapObject, X>,
        Y: heap_layout::AllowFrom<TaggedHeapObject, Z>,
    {
        is_read_only::<V, T, W, X>(value) || is_read_only::<V, U, Y, Z>(value)
    }

    #[inline]
    pub unsafe fn allow_from_heap_object_read_only_tagged<V: Copy, W: Copy, X: Copy, Y: Copy>(
        value: TaggedHeapObjectReadOnly,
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
    pub unsafe fn allow_from_union_tagged_2<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        value: TaggedUnion<Union<U, V>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        W: heap_layout::AllowFrom<X, Y>,
        TaggedUnion<Union<Z, T2>, X>: New<usize>,
        CastTraitsByteArray: heap_layout::AllowFrom<X, ()>,
    {
        is_union_union_tagged::<Union<U, V>, T, W, X, Y, Z, T2>(value)
            || is_union_union_tagged::<Union<U, V>, ByteArray, CastTraitsByteArray, X, (), Z, T2>(value)
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_union_tagged<U: Copy, V: Copy>(value: TaggedFixedArrayUnionFixedArray) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    {
        is_fixed_array::<T, U, V>(value) || is_fixed_array::<ByteArray, CastTraitsByteArray, ()>(value)
    }

    #[inline]
    pub unsafe fn allow_from_tagged_union<U: Copy, V: Copy, W: Copy, X: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        V: heap_layout::AllowFrom<W, X>,
        W: New<usize>,
        CastTraitsByteArray: heap_layout::AllowFrom<W, ()>,
    {
        is_union_tagged_2::<U, T, V, W, X>(value)
            || is_union_tagged_2::<U, ByteArray, CastTraitsByteArray, W, ()>(value)
    }

    #[inline]
    pub unsafe fn allow_from_weak_tagged<U: Copy, V: Copy, W: Copy>(value: TaggedWeak<Weak<U>>) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    {
        is_weak::<U, T, V, W>(value) || is_weak::<U, ByteArray, CastTraitsByteArray, ()>(value)
    }

    #[inline]
    pub unsafe fn allow_from_heap_object_weak_tagged<U: Copy, V: Copy>(value: TaggedHeapObjectWeak) -> bool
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
        is_2::<U_2, TaggedHeapObject, T, V, W>(value)
            || is::<Tagged<U_2>, CastTraitsImplWeak<Weak<U>>, U_2, (), (), false, (), (), (), false, (), (), (), ()>(
                value,
            )
    }

    #[inline]
    pub unsafe fn allow_from_cleared_weak_value_2(value: TaggedClearedWeakValue) -> bool {
        is_cleared_weak_value::<T>(value)
            || is::<
                TaggedClearedWeakValue,
                CastTraitsImplWeak<Weak<U>>,
                ClearedWeakValue,
                (),
                (),
                true,
                (),
                (),
                (),
                true,
                (),
                (),
                (),
                (),
            >(value)
    }

    #[inline]
    pub unsafe fn allow_from_read_only_tagged_2<V: Copy, W: Copy, X: Copy>(
        value: TaggedReadOnly<ReadOnly<V>, Tagged<V>>,
    ) -> bool
    where
        W: heap_layout::AllowFrom<TaggedHeapObject, X>,
    {
        is_read_only::<V, T, W, X>(value)
            || is::<
                TaggedReadOnly<ReadOnly<V>, Tagged<V>>,
                CastTraitsImplWeak<Weak<U>>,
                ReadOnly<V>,
                (),
                (),
                false,
                (),
                (),
                (),
                false,
                (),
                (),
                (),
                (),
            >(value)
    }

    #[inline]
    pub unsafe fn allow_from_heap_object_read_only_tagged_2<V: Copy, W: Copy>(value: TaggedHeapObjectReadOnly) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    {
        is_heap_object_read_only::<T, V, W>(value)
            || is::<
                TaggedHeapObjectReadOnly,
                CastTraitsImplWeak<Weak<U>>,
                ReadOnly<HeapObject>,
                (),
                (),
                false,
                (),
                (),
                (),
                false,
                (),
                (),
                (),
                (),
            >(value)
    }

    #[inline]
    pub unsafe fn allow_from_smi_tagged_2<V: Copy, W: Copy>(value: TaggedSmi) -> bool
    where
        V: heap_layout::AllowFrom<TaggedObject, W>,
    {
        is_smi::<T, V, W>(value)
            || is::<TaggedSmi, CastTraitsImplWeak<Weak<U>>, Smi, (), (), false, (), (), (), false, (), (), (), ()>(
                value,
            )
    }

    #[inline]
    pub unsafe fn allow_from_union_tagged_3<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        value: TaggedUnion<Union<V, W>, X>,
    ) -> bool
    where
        Y: heap_layout::AllowFrom<X, Z>,
    {
        is_union_tagged::<Union<V, W>, X, T, Y, Z>(value)
            || is::<
                TaggedUnion<Union<V, W>, X>,
                CastTraitsImplWeak<Weak<U>>,
                Union<V, W>,
                (),
                (),
                false,
                (),
                (),
                (),
                false,
                (),
                (),
                (),
                (),
            >(value)
    }

    #[inline]
    pub unsafe fn allow_from_union_tagged_4<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        value: TaggedUnion<Union<V, W>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        X: heap_layout::AllowFrom<TaggedHeapObject, Y>,
        T2: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        is_union_union_tagged::<Union<V, W>, T, X, TaggedHeapObject, Y, Z, ByteArray>(value)
            || is_weak_union_tagged::<V, W, U, T2>(value)
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_union_tagged_2<V: Copy, W: Copy, X: Copy>(
        value: TaggedFixedArrayUnionFixedArray,
    ) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
        X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        is_fixed_array::<T, V, W>(value) || is_weak_fixed_array_union_tagged::<U, X>(value)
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
        is_union_tagged_2::<U_2, T, V, W, X>(value) || is_weak_tagged::<U_2, U, Y>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_smi_union_tagged<V: Copy, W: Copy, X: Copy>(value: TaggedSmiUnionFixedArrayWeak) -> bool
    where
        V: heap_layout::AllowFrom<TaggedObject, W>,
        X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        is_union_union_tagged::<UnionFixedArrayWeakSmi, T, V, TaggedObject, W, Smi, FixedArray>(value)
            || is_weak_tagged::<UnionFixedArrayWeakSmi, U, X>(value)
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_weak_union_tagged<V: Copy, W: Copy, X: Copy>(
        value: TaggedFixedArrayWeakUnionByteArrayWeak,
    ) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
        X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        is_union_union_tagged::<UnionByteArrayWeakFixedArrayWeak, T, V, TaggedHeapObject, W, FixedArray, ByteArray>(
            value,
        ) || is_weak_fixed_array_weak_union_tagged::<U, X>(value)
    }

    #[inline]
    pub unsafe fn allow_from_weak_tagged_2<V: Copy, W: Copy, X: Copy, Y: Copy>(value: TaggedWeak<Weak<V>>) -> bool
    where
        W: heap_layout::AllowFrom<TaggedHeapObject, X>,
        Y: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        is_weak::<V, T, W, X>(value) || is_weak_weak_tagged::<V, U, Y>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_heap_object_weak_tagged_2<V: Copy, W: Copy, X: Copy>(value: TaggedHeapObjectWeak) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
        X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        is_heap_object_weak::<T, V, W>(value) || is_weak_heap_object::<U, X>(value)
    }
}

impl<T: Copy> CastTraitsImplUnion<Union<Smi, T>> {
    #[inline]
    pub unsafe fn allow_from_union_tagged_5<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        value: TaggedUnion<Union<U, V>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        W: heap_layout::AllowFrom<X, Y>,
        TaggedUnion<Union<Z, T2>, X>: New<usize>,
    {
        is_smi_union::<Union<U, V>>(value) || is_union_union_tagged::<Union<U, V>, T, W, X, Y, Z, T2>(value)
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_union_tagged_3<U: Copy, V: Copy>(
        value: TaggedFixedArrayUnionFixedArray,
    ) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    {
        is_smi_union::<UnionFixedArrayWeakFixedArray>(value) || is_fixed_array::<T, U, V>(value)
    }

    #[inline]
    pub unsafe fn allow_from_tagged_union_3<U: Copy, V: Copy, W: Copy, X: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        V: heap_layout::AllowFrom<W, X>,
        W: New<usize>,
    {
        is_smi_union::<U>(value) || is_union_tagged_2::<U, T, V, W, X>(value)
    }

    #[inline]
    pub unsafe fn allow_from_weak_tagged_3<U: Copy, V: Copy, W: Copy>(value: TaggedWeak<Weak<U>>) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    {
        is_smi_weak::<U>(value) || is_weak::<U, T, V, W>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_heap_object_weak_tagged_3<U: Copy, V: Copy>(value: TaggedHeapObjectWeak) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    {
        is_heap_object_weak_smi(value) || is_heap_object_weak::<T, U, V>(value)
    }
}

impl CastTraitsImplUnion<UnionHeapNumberBigInt> {
    #[inline]
    pub unsafe fn allow_from_tagged_3<U: Copy>(value: Tagged<U>) -> bool {
        is_2::<U, TaggedHeapObject, Smi, CastTraitsSmi, ()>(value)
            || (is_2::<U, TaggedHeapObject, HeapNumber, CastTraitsHeapNumber, ()>(value)
                || (is_2::<U, TaggedHeapObject, BigInt, CastTraitsBigInt, ()>(value)
                    || (is_2::<U, TaggedHeapObject, String, CastTraitsString, ()>(value)
                        || (is_2::<U, TaggedHeapObject, Symbol, CastTraitsSymbol, ()>(value)
                            || (is_2::<U, TaggedHeapObject, Boolean, CastTraitsBoolean, ()>(value)
                                || (is_2::<U, TaggedHeapObject, Null, CastTraitsNull, ()>(value)
                                    || (is_2::<U, TaggedHeapObject, Undefined, CastTraitsUndefined, ()>(value)
                                        || is_2::<U, TaggedHeapObject, JSReceiver, CastTraitsJSReceiver, ()>(
                                            value,
                                        ))))))))
    }

    #[inline]
    pub unsafe fn allow_from_tagged_4<T: Copy, U: Copy>(value: T) -> bool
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
        is::<T, CastTraitsImpl<Smi>, U, CastTraitsSmi, (), false, (), CastTraitsSmi, (), false, (), (), (), ()>(value)
            || (is::<
                T,
                CastTraitsImpl<HeapNumber>,
                U,
                CastTraitsHeapNumber,
                (),
                false,
                (),
                CastTraitsHeapNumber,
                (),
                false,
                (),
                (),
                (),
                (),
            >(value)
                || (is::<
                    T,
                    CastTraitsImpl<BigInt>,
                    U,
                    CastTraitsBigInt,
                    (),
                    false,
                    (),
                    CastTraitsBigInt,
                    (),
                    false,
                    (),
                    (),
                    (),
                    (),
                >(value)
                    || (is::<
                        T,
                        CastTraitsImpl<String>,
                        U,
                        CastTraitsString,
                        (),
                        false,
                        (),
                        CastTraitsString,
                        (),
                        false,
                        (),
                        (),
                        (),
                        (),
                    >(value)
                        || (is::<
                            T,
                            CastTraitsImpl<Symbol>,
                            U,
                            CastTraitsSymbol,
                            (),
                            false,
                            (),
                            CastTraitsSymbol,
                            (),
                            false,
                            (),
                            (),
                            (),
                            (),
                        >(value)
                            || (is::<
                                T,
                                CastTraitsImpl<Boolean>,
                                U,
                                CastTraitsBoolean,
                                (),
                                false,
                                (),
                                CastTraitsBoolean,
                                (),
                                false,
                                (),
                                (),
                                (),
                                (),
                            >(value)
                                || (is::<
                                    T,
                                    CastTraitsImpl<Null>,
                                    U,
                                    CastTraitsNull,
                                    (),
                                    false,
                                    (),
                                    CastTraitsNull,
                                    (),
                                    false,
                                    (),
                                    (),
                                    (),
                                    (),
                                >(value)
                                    || (is::<
                                        T,
                                        CastTraitsImpl<Undefined>,
                                        U,
                                        CastTraitsUndefined,
                                        (),
                                        false,
                                        (),
                                        CastTraitsUndefined,
                                        (),
                                        false,
                                        (),
                                        (),
                                        (),
                                        (),
                                    >(value)
                                        || is::<
                                            T,
                                            CastTraitsImpl<JSReceiver>,
                                            U,
                                            CastTraitsJSReceiver,
                                            (),
                                            false,
                                            (),
                                            CastTraitsJSReceiver,
                                            (),
                                            false,
                                            (),
                                            (),
                                            (),
                                            (),
                                        >(value))))))))
    }

    #[inline]
    pub unsafe fn allow_from_read_only_tagged_3<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        is_read_only::<T, Smi, CastTraitsSmi, ()>(value)
            || (is_read_only::<T, HeapNumber, CastTraitsHeapNumber, ()>(value)
                || (is_read_only::<T, BigInt, CastTraitsBigInt, ()>(value)
                    || (is_read_only::<T, String, CastTraitsString, ()>(value)
                        || (is_read_only::<T, Symbol, CastTraitsSymbol, ()>(value)
                            || (is_read_only::<T, Boolean, CastTraitsBoolean, ()>(value)
                                || (is_read_only::<T, Null, CastTraitsNull, ()>(value)
                                    || (is_read_only::<T, Undefined, CastTraitsUndefined, ()>(value)
                                        || is_read_only::<T, JSReceiver, CastTraitsJSReceiver, ()>(value))))))))
    }

    #[inline]
    pub unsafe fn allow_from_union_tagged_6<T: Copy, U: Copy, V: Copy>(value: TaggedUnion<Union<T, U>, V>) -> bool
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
        is_union_tagged::<Union<T, U>, V, Smi, CastTraitsSmi, ()>(value)
            || (is_union_tagged::<Union<T, U>, V, HeapNumber, CastTraitsHeapNumber, ()>(value)
                || (is_union_tagged::<Union<T, U>, V, BigInt, CastTraitsBigInt, ()>(value)
                    || (is_union_tagged::<Union<T, U>, V, String, CastTraitsString, ()>(value)
                        || (is_union_tagged::<Union<T, U>, V, Symbol, CastTraitsSymbol, ()>(value)
                            || (is_union_tagged::<Union<T, U>, V, Boolean, CastTraitsBoolean, ()>(value)
                                || (is_union_tagged::<Union<T, U>, V, Null, CastTraitsNull, ()>(value)
                                    || (is_union_tagged::<Union<T, U>, V, Undefined, CastTraitsUndefined, ()>(
                                        value,
                                    ) || is_union_tagged::<
                                        Union<T, U>,
                                        V,
                                        JSReceiver,
                                        CastTraitsJSReceiver,
                                        (),
                                    >(value))))))))
    }

    #[inline]
    pub unsafe fn allow_from_union_tagged_7<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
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
        is_smi_union::<Union<T, U>>(value)
            || (is_union_union_tagged::<Union<T, U>, HeapNumber, CastTraitsHeapNumber, V, (), W, X>(value)
                || (is_union_union_tagged::<Union<T, U>, BigInt, CastTraitsBigInt, V, (), W, X>(value)
                    || (is_union_union_tagged::<Union<T, U>, String, CastTraitsString, V, (), W, X>(value)
                        || (is_union_union_tagged::<Union<T, U>, Symbol, CastTraitsSymbol, V, (), W, X>(value)
                            || (is_union_union_tagged::<Union<T, U>, Boolean, CastTraitsBoolean, V, (), W, X>(
                                value,
                            ) || (is_union_union_tagged::<Union<T, U>, Null, CastTraitsNull, V, (), W, X>(
                                value,
                            ) || (is_union_union_tagged::<
                                Union<T, U>,
                                Undefined,
                                CastTraitsUndefined,
                                V,
                                (),
                                W,
                                X,
                            >(value)
                                || is_union_union_tagged::<
                                    Union<T, U>,
                                    JSReceiver,
                                    CastTraitsJSReceiver,
                                    V,
                                    (),
                                    W,
                                    X,
                                >(value))))))))
    }

    #[inline]
    pub unsafe fn allow_from_tagged_union_4<U: Copy, T: Copy>(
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
        is_smi_union::<U>(value)
            || (is_union_tagged_2::<U, HeapNumber, CastTraitsHeapNumber, T, ()>(value)
                || (is_union_tagged_2::<U, BigInt, CastTraitsBigInt, T, ()>(value)
                    || (is_union_tagged_2::<U, String, CastTraitsString, T, ()>(value)
                        || (is_union_tagged_2::<U, Symbol, CastTraitsSymbol, T, ()>(value)
                            || (is_union_tagged_2::<U, Boolean, CastTraitsBoolean, T, ()>(value)
                                || (is_union_tagged_2::<U, Null, CastTraitsNull, T, ()>(value)
                                    || (is_union_tagged_2::<U, Undefined, CastTraitsUndefined, T, ()>(value)
                                        || is_union_tagged_2::<U, JSReceiver, CastTraitsJSReceiver, T, ()>(value))))))))
    }

    #[inline]
    pub unsafe fn allow_from_weak_tagged_4<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
        is_smi_weak::<T>(value)
            || (is_weak::<T, HeapNumber, CastTraitsHeapNumber, ()>(value)
                || (is_weak::<T, BigInt, CastTraitsBigInt, ()>(value)
                    || (is_weak::<T, String, CastTraitsString, ()>(value)
                        || (is_weak::<T, Symbol, CastTraitsSymbol, ()>(value)
                            || (is_weak::<T, Boolean, CastTraitsBoolean, ()>(value)
                                || (is_weak::<T, Null, CastTraitsNull, ()>(value)
                                    || (is_weak::<T, Undefined, CastTraitsUndefined, ()>(value)
                                        || is_weak::<T, JSReceiver, CastTraitsJSReceiver, ()>(value))))))))
    }
}

impl CastTraitsImplUnion<UnionHeapNumberBigInt_2> {
    #[inline]
    pub unsafe fn allow_from_tagged_3<U: Copy>(value: Tagged<U>) -> bool {
        is_2::<U, TaggedHeapObject, Smi, CastTraitsSmi, ()>(value)
            || (is_2::<U, TaggedHeapObject, HeapNumber, CastTraitsHeapNumber, ()>(value)
                || (is_2::<U, TaggedHeapObject, BigInt, CastTraitsBigInt, ()>(value)
                    || (is_2::<U, TaggedHeapObject, String, CastTraitsString, ()>(value)
                        || (is_2::<U, TaggedHeapObject, Symbol, CastTraitsSymbol, ()>(value)
                            || (is_2::<U, TaggedHeapObject, Boolean, CastTraitsBoolean, ()>(value)
                                || (is_2::<U, TaggedHeapObject, Null, CastTraitsNull, ()>(value)
                                    || is_2::<U, TaggedHeapObject, Undefined, CastTraitsUndefined, ()>(value)))))))
    }

    #[inline]
    pub unsafe fn allow_from_tagged_4<T: Copy, U: Copy>(value: T) -> bool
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
        is::<T, CastTraitsImpl<Smi>, U, CastTraitsSmi, (), false, (), CastTraitsSmi, (), false, (), (), (), ()>(value)
            || (is::<
                T,
                CastTraitsImpl<HeapNumber>,
                U,
                CastTraitsHeapNumber,
                (),
                false,
                (),
                CastTraitsHeapNumber,
                (),
                false,
                (),
                (),
                (),
                (),
            >(value)
                || (is::<
                    T,
                    CastTraitsImpl<BigInt>,
                    U,
                    CastTraitsBigInt,
                    (),
                    false,
                    (),
                    CastTraitsBigInt,
                    (),
                    false,
                    (),
                    (),
                    (),
                    (),
                >(value)
                    || (is::<
                        T,
                        CastTraitsImpl<String>,
                        U,
                        CastTraitsString,
                        (),
                        false,
                        (),
                        CastTraitsString,
                        (),
                        false,
                        (),
                        (),
                        (),
                        (),
                    >(value)
                        || (is::<
                            T,
                            CastTraitsImpl<Symbol>,
                            U,
                            CastTraitsSymbol,
                            (),
                            false,
                            (),
                            CastTraitsSymbol,
                            (),
                            false,
                            (),
                            (),
                            (),
                            (),
                        >(value)
                            || (is::<
                                T,
                                CastTraitsImpl<Boolean>,
                                U,
                                CastTraitsBoolean,
                                (),
                                false,
                                (),
                                CastTraitsBoolean,
                                (),
                                false,
                                (),
                                (),
                                (),
                                (),
                            >(value)
                                || (is::<
                                    T,
                                    CastTraitsImpl<Null>,
                                    U,
                                    CastTraitsNull,
                                    (),
                                    false,
                                    (),
                                    CastTraitsNull,
                                    (),
                                    false,
                                    (),
                                    (),
                                    (),
                                    (),
                                >(value)
                                    || is::<
                                        T,
                                        CastTraitsImpl<Undefined>,
                                        U,
                                        CastTraitsUndefined,
                                        (),
                                        false,
                                        (),
                                        CastTraitsUndefined,
                                        (),
                                        false,
                                        (),
                                        (),
                                        (),
                                        (),
                                    >(value)))))))
    }

    #[inline]
    pub unsafe fn allow_from_read_only_tagged_3<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        is_read_only::<T, Smi, CastTraitsSmi, ()>(value)
            || (is_read_only::<T, HeapNumber, CastTraitsHeapNumber, ()>(value)
                || (is_read_only::<T, BigInt, CastTraitsBigInt, ()>(value)
                    || (is_read_only::<T, String, CastTraitsString, ()>(value)
                        || (is_read_only::<T, Symbol, CastTraitsSymbol, ()>(value)
                            || (is_read_only::<T, Boolean, CastTraitsBoolean, ()>(value)
                                || (is_read_only::<T, Null, CastTraitsNull, ()>(value)
                                    || is_read_only::<T, Undefined, CastTraitsUndefined, ()>(value)))))))
    }

    #[inline]
    pub unsafe fn allow_from_union_tagged_6<T: Copy, U: Copy, V: Copy>(value: TaggedUnion<Union<T, U>, V>) -> bool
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
        is_union_tagged::<Union<T, U>, V, Smi, CastTraitsSmi, ()>(value)
            || (is_union_tagged::<Union<T, U>, V, HeapNumber, CastTraitsHeapNumber, ()>(value)
                || (is_union_tagged::<Union<T, U>, V, BigInt, CastTraitsBigInt, ()>(value)
                    || (is_union_tagged::<Union<T, U>, V, String, CastTraitsString, ()>(value)
                        || (is_union_tagged::<Union<T, U>, V, Symbol, CastTraitsSymbol, ()>(value)
                            || (is_union_tagged::<Union<T, U>, V, Boolean, CastTraitsBoolean, ()>(value)
                                || (is_union_tagged::<Union<T, U>, V, Null, CastTraitsNull, ()>(value)
                                    || is_union_tagged::<Union<T, U>, V, Undefined, CastTraitsUndefined, ()>(
                                        value,
                                    )))))))
    }

    #[inline]
    pub unsafe fn allow_from_union_tagged_7<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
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
        is_smi_union::<Union<T, U>>(value)
            || (is_union_union_tagged::<Union<T, U>, HeapNumber, CastTraitsHeapNumber, V, (), W, X>(value)
                || (is_union_union_tagged::<Union<T, U>, BigInt, CastTraitsBigInt, V, (), W, X>(value)
                    || (is_union_union_tagged::<Union<T, U>, String, CastTraitsString, V, (), W, X>(value)
                        || (is_union_union_tagged::<Union<T, U>, Symbol, CastTraitsSymbol, V, (), W, X>(value)
                            || (is_union_union_tagged::<Union<T, U>, Boolean, CastTraitsBoolean, V, (), W, X>(
                                value,
                            ) || (is_union_union_tagged::<Union<T, U>, Null, CastTraitsNull, V, (), W, X>(
                                value,
                            ) || is_union_union_tagged::<
                                Union<T, U>,
                                Undefined,
                                CastTraitsUndefined,
                                V,
                                (),
                                W,
                                X,
                            >(value)))))))
    }

    #[inline]
    pub unsafe fn allow_from_tagged_union_4<U: Copy, T: Copy>(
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
        is_smi_union::<U>(value)
            || (is_union_tagged_2::<U, HeapNumber, CastTraitsHeapNumber, T, ()>(value)
                || (is_union_tagged_2::<U, BigInt, CastTraitsBigInt, T, ()>(value)
                    || (is_union_tagged_2::<U, String, CastTraitsString, T, ()>(value)
                        || (is_union_tagged_2::<U, Symbol, CastTraitsSymbol, T, ()>(value)
                            || (is_union_tagged_2::<U, Boolean, CastTraitsBoolean, T, ()>(value)
                                || (is_union_tagged_2::<U, Null, CastTraitsNull, T, ()>(value)
                                    || is_union_tagged_2::<U, Undefined, CastTraitsUndefined, T, ()>(value)))))))
    }

    #[inline]
    pub unsafe fn allow_from_weak_tagged_4<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
        is_smi_weak::<T>(value)
            || (is_weak::<T, HeapNumber, CastTraitsHeapNumber, ()>(value)
                || (is_weak::<T, BigInt, CastTraitsBigInt, ()>(value)
                    || (is_weak::<T, String, CastTraitsString, ()>(value)
                        || (is_weak::<T, Symbol, CastTraitsSymbol, ()>(value)
                            || (is_weak::<T, Boolean, CastTraitsBoolean, ()>(value)
                                || (is_weak::<T, Null, CastTraitsNull, ()>(value)
                                    || is_weak::<T, Undefined, CastTraitsUndefined, ()>(value)))))))
    }
}

impl CastTraitsImplUnion<UnionHeapObject> {
    #[inline]
    pub unsafe fn allow_from_tagged_3<U: Copy>(value: Tagged<U>) -> bool {
        is_2::<U, TaggedHeapObject, Smi, CastTraitsSmi, ()>(value)
            || (is_2::<U, TaggedHeapObject, HeapObject, CastTraitsHeapObject, ()>(value)
                || is::<
                    Tagged<U>,
                    CastTraitsImplWeak<Weak<HeapObject>>,
                    U,
                    (),
                    (),
                    false,
                    (),
                    (),
                    (),
                    false,
                    (),
                    (),
                    (),
                    (),
                >(value))
    }

    #[inline]
    pub unsafe fn allow_from_tagged_4<T: Copy, U: Copy>(value: T) -> bool
    where
        CastTraitsSmi: heap_layout::AllowFrom<T, ()>,
        CastTraitsHeapObject: heap_layout::AllowFrom<T, ()>,
    {
        is::<T, CastTraitsImpl<Smi>, U, CastTraitsSmi, (), false, (), CastTraitsSmi, (), false, (), (), (), ()>(value)
            || (is::<
                T,
                CastTraitsImpl<HeapObject>,
                U,
                CastTraitsHeapObject,
                (),
                false,
                (),
                CastTraitsHeapObject,
                (),
                false,
                (),
                (),
                (),
                (),
            >(value)
                || is::<T, CastTraitsImplWeak<Weak<HeapObject>>, U, (), (), false, (), (), (), false, (), (), (), ()>(
                    value,
                ))
    }

    #[inline]
    pub unsafe fn allow_from_read_only_tagged_3<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        is_read_only::<T, Smi, CastTraitsSmi, ()>(value)
            || (is_read_only::<T, HeapObject, CastTraitsHeapObject, ()>(value)
                || is::<
                    TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
                    CastTraitsImplWeak<Weak<HeapObject>>,
                    ReadOnly<T>,
                    (),
                    (),
                    false,
                    (),
                    (),
                    (),
                    false,
                    (),
                    (),
                    (),
                    (),
                >(value))
    }

    #[inline]
    pub unsafe fn allow_from_union_tagged_6<T: Copy, U: Copy, V: Copy>(value: TaggedUnion<Union<T, U>, V>) -> bool
    where
        CastTraitsSmi: heap_layout::AllowFrom<V, ()>,
        CastTraitsHeapObject: heap_layout::AllowFrom<V, ()>,
    {
        is_union_tagged::<Union<T, U>, V, Smi, CastTraitsSmi, ()>(value)
            || (is_union_tagged::<Union<T, U>, V, HeapObject, CastTraitsHeapObject, ()>(value)
                || is::<
                    TaggedUnion<Union<T, U>, V>,
                    CastTraitsImplWeak<Weak<HeapObject>>,
                    Union<T, U>,
                    (),
                    (),
                    false,
                    (),
                    (),
                    (),
                    false,
                    (),
                    (),
                    (),
                    (),
                >(value))
    }

    #[inline]
    pub unsafe fn allow_from_union_tagged_7<T: Copy, U: Copy, V: Copy>(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        is_smi_union::<Union<T, U>>(value)
            || (is_union_union_tagged::<
                Union<T, U>,
                HeapObject,
                CastTraitsHeapObject,
                TaggedHeapObject,
                (),
                V,
                ByteArray,
            >(value)
                || is_weak_union_tagged::<T, U, HeapObject, CastTraitsHeapObject>(value))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_tagged_union_4<U: Copy, T: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        CastTraitsHeapObject: heap_layout::AllowFrom<T, ()>,
        T: New<usize>,
    {
        is_smi_union::<U>(value)
            || (is_union_tagged_2::<U, HeapObject, CastTraitsHeapObject, T, ()>(value)
                || is_weak_tagged::<U, HeapObject, CastTraitsHeapObject>(value))
    }

    #[inline]
    pub unsafe fn allow_from_weak_tagged_4<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
        is_smi_weak::<T>(value)
            || (is_weak::<T, HeapObject, CastTraitsHeapObject, ()>(value)
                || is_weak_weak_tagged::<T, HeapObject, CastTraitsHeapObject>(value))
    }
}

impl CastTraitsImplUnion<UnionFixedArrayWeakSmi> {
    #[inline]
    pub unsafe fn allow_from_union_tagged_6<T: Copy, U: Copy>(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        is_smi_union::<Union<T, U>>(value) || is_weak_union_tagged::<T, U, FixedArray, CastTraitsFixedArray>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_tagged_union_4<U: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        is_smi_union::<U>(value) || is_weak_tagged::<U, FixedArray, CastTraitsFixedArray>(value)
    }

    #[inline]
    pub unsafe fn allow_from_weak_tagged_4<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
        is_smi_weak::<T>(value) || is_weak_weak_tagged::<T, FixedArray, CastTraitsFixedArray>(value)
    }
}

impl CastTraitsImplUnion<UnionByteArrayFixedArrayWeak> {
    #[inline]
    pub unsafe fn allow_from_tagged_3<U: Copy>(value: Tagged<U>) -> bool {
        is::<Tagged<U>, CastTraitsImplWeak<Weak<FixedArray>>, U, (), (), false, (), (), (), false, (), (), (), ()>(
            value,
        ) || is_2::<U, TaggedHeapObject, ByteArray, CastTraitsByteArray, ()>(value)
    }

    #[inline]
    pub unsafe fn allow_from_read_only_tagged_3<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        is::<
            TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
            CastTraitsImplWeak<Weak<FixedArray>>,
            ReadOnly<T>,
            (),
            (),
            false,
            (),
            (),
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
            || is_read_only::<T, ByteArray, CastTraitsByteArray, ()>(value)
    }

    #[inline]
    pub unsafe fn allow_from_union_tagged_6<T: Copy, U: Copy, V: Copy>(value: TaggedUnion<Union<T, U>, V>) -> bool
    where
        CastTraitsByteArray: heap_layout::AllowFrom<V, ()>,
    {
        is::<
            TaggedUnion<Union<T, U>, V>,
            CastTraitsImplWeak<Weak<FixedArray>>,
            Union<T, U>,
            (),
            (),
            false,
            (),
            (),
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
            || is_union_tagged::<Union<T, U>, V, ByteArray, CastTraitsByteArray, ()>(value)
    }

    #[inline]
    pub unsafe fn allow_from_union_tagged_7<T: Copy, U: Copy, V: Copy>(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        is_weak_union_tagged::<T, U, FixedArray, CastTraitsFixedArray>(value)
            || is_union_union_tagged::<Union<T, U>, ByteArray, CastTraitsByteArray, TaggedHeapObject, (), V, ByteArray>(
                value,
            )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_tagged_union_4<U: Copy, T: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        CastTraitsByteArray: heap_layout::AllowFrom<T, ()>,
        T: New<usize>,
    {
        is_weak_tagged::<U, FixedArray, CastTraitsFixedArray>(value)
            || is_union_tagged_2::<U, ByteArray, CastTraitsByteArray, T, ()>(value)
    }

    #[inline]
    pub unsafe fn allow_from_weak_tagged_4<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
        is_weak_weak_tagged::<T, FixedArray, CastTraitsFixedArray>(value)
            || is_weak::<T, ByteArray, CastTraitsByteArray, ()>(value)
    }
}

impl CastTraitsImplUnion<UnionByteArrayWeakFixedArrayWeak> {
    #[inline]
    pub unsafe fn allow_from_union_tagged_6<T: Copy, U: Copy>(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        is_weak_union_tagged::<T, U, FixedArray, CastTraitsFixedArray>(value)
            || is_weak_union_tagged::<T, U, ByteArray, CastTraitsByteArray>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_tagged_union_4<U: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        is_weak_tagged::<U, FixedArray, CastTraitsFixedArray>(value)
            || is_weak_tagged::<U, ByteArray, CastTraitsByteArray>(value)
    }

    #[inline]
    pub unsafe fn allow_from_weak_tagged_4<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
        is_weak_weak_tagged::<T, FixedArray, CastTraitsFixedArray>(value)
            || is_weak_weak_tagged::<T, ByteArray, CastTraitsByteArray>(value)
    }
}

impl AllowFrom<TaggedSmiUnionTrustedObject, Union<Smi, TrustedObject>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<UnionInterpreterData>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedSmiUnionTrustedObject) -> bool {
        CastTraitsImplUnion::<UnionInterpreterData>::allow_from_bytecode_array(value)
    }
}

impl<V: Copy, U_2: Copy, T: Copy, U: Copy, W: Copy, X: Copy, Y: Copy, const N: bool, Z: Copy, T2: Copy, T2_2: Copy>
    AllowFrom<V, U_2, W, X, N, Y, Z, T2, T2_2> for CastTraitsImplUnion<Union<T, U>>
where
    W: AllowFrom<V, U_2, X, Y, N, (), (), (), ()>,
    Z: AllowFrom<V, U_2, T2, T2_2, N, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn allow_from(value: V) -> bool {
        CastTraitsImplUnion::<Union<T, U>>::allow_from::<V, W, U_2, X, Y, N, Z, T2, T2_2>(value)
    }
}

impl<U: Copy> AllowFrom<Tagged<U>, U, (), (), false, (), (), (), ()> for CastTraitsImplUnion<UnionHeapNumberBigInt> {
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<U>) -> bool {
        CastTraitsImplUnion::<UnionHeapNumberBigInt>::allow_from_tagged_3::<U>(value)
    }
}

#[cfg(feature = "unittests")]
impl AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<UnionHeapNumberBigInt>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedClearedWeakValue) -> bool {
        CastTraitsImplUnion::<UnionHeapNumberBigInt>::allow_from_js_any_cleared_weak_value(value)
    }
}

impl<T: Copy> AllowFrom<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<UnionHeapNumberBigInt>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        CastTraitsImplUnion::<UnionHeapNumberBigInt>::allow_from_read_only_tagged_3::<T>(value)
    }
}

#[cfg(feature = "unittests")]
impl AllowFrom<TaggedHeapObjectReadOnly, ReadOnly<HeapObject>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<UnionHeapNumberBigInt>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObjectReadOnly) -> bool {
        CastTraitsImplUnion::<UnionHeapNumberBigInt>::allow_from_js_any_heap_object_read_only(value)
    }
}

#[cfg(feature = "unittests")]
impl AllowFrom<TaggedSmi, Smi, (), (), false, (), (), (), ()> for CastTraitsImplUnion<UnionHeapNumberBigInt> {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedSmi) -> bool {
        CastTraitsImplUnion::<UnionHeapNumberBigInt>::allow_from_js_any_smi(value)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AllowFrom<
        TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        Union<T, U>,
        V,
        W,
        false,
        X,
        (),
        (),
        (),
    > for CastTraitsImplUnion<UnionHeapNumberBigInt>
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
    #[inline(always)]
    unsafe fn allow_from(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        CastTraitsImplUnion::<UnionHeapNumberBigInt>::allow_from_union_tagged_7::<T, U, V, W, X>(value)
    }
}

impl<T: Copy> AllowFrom<TaggedWeak<Weak<T>>, Weak<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<UnionHeapNumberBigInt>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedWeak<Weak<T>>) -> bool {
        CastTraitsImplUnion::<UnionHeapNumberBigInt>::allow_from_weak_tagged_4::<T>(value)
    }
}

#[cfg(feature = "unittests")]
impl AllowFrom<TaggedHeapObjectWeak, Weak<HeapObject>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<UnionHeapNumberBigInt>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObjectWeak) -> bool {
        CastTraitsImplUnion::<UnionHeapNumberBigInt>::allow_from_js_any_heap_object_weak(value)
    }
}

impl<U: Copy> AllowFrom<Tagged<U>, U, (), (), false, (), (), (), ()> for CastTraitsImplUnion<UnionHeapNumberBigInt_2> {
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<U>) -> bool {
        CastTraitsImplUnion::<UnionHeapNumberBigInt_2>::allow_from_tagged_3::<U>(value)
    }
}

#[cfg(feature = "unittests")]
impl AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<UnionHeapNumberBigInt_2>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedClearedWeakValue) -> bool {
        CastTraitsImplUnion::<UnionHeapNumberBigInt_2>::allow_from_js_primitive_cleared_weak_value(value)
    }
}

impl<T: Copy> AllowFrom<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<UnionHeapNumberBigInt_2>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        CastTraitsImplUnion::<UnionHeapNumberBigInt_2>::allow_from_read_only_tagged_3::<T>(value)
    }
}

#[cfg(feature = "unittests")]
impl AllowFrom<TaggedHeapObjectReadOnly, ReadOnly<HeapObject>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<UnionHeapNumberBigInt_2>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObjectReadOnly) -> bool {
        CastTraitsImplUnion::<UnionHeapNumberBigInt_2>::allow_from_js_primitive_heap_object_read_only(value)
    }
}

#[cfg(feature = "unittests")]
impl AllowFrom<TaggedSmi, Smi, (), (), false, (), (), (), ()> for CastTraitsImplUnion<UnionHeapNumberBigInt_2> {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedSmi) -> bool {
        CastTraitsImplUnion::<UnionHeapNumberBigInt_2>::allow_from_js_primitive_smi(value)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AllowFrom<
        TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        Union<T, U>,
        V,
        W,
        false,
        X,
        (),
        (),
        (),
    > for CastTraitsImplUnion<UnionHeapNumberBigInt_2>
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
    #[inline(always)]
    unsafe fn allow_from(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        CastTraitsImplUnion::<UnionHeapNumberBigInt_2>::allow_from_union_tagged_7::<T, U, V, W, X>(value)
    }
}

impl<T: Copy> AllowFrom<TaggedWeak<Weak<T>>, Weak<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<UnionHeapNumberBigInt_2>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedWeak<Weak<T>>) -> bool {
        CastTraitsImplUnion::<UnionHeapNumberBigInt_2>::allow_from_weak_tagged_4::<T>(value)
    }
}

#[cfg(feature = "unittests")]
impl AllowFrom<TaggedHeapObjectWeak, Weak<HeapObject>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<UnionHeapNumberBigInt_2>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObjectWeak) -> bool {
        CastTraitsImplUnion::<UnionHeapNumberBigInt_2>::allow_from_js_primitive_heap_object_weak(value)
    }
}

impl<U: Copy> AllowFrom<Tagged<U>, U, (), (), false, (), (), (), ()> for CastTraitsImplUnion<UnionHeapObject> {
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<U>) -> bool {
        CastTraitsImplUnion::<UnionHeapObject>::allow_from_tagged_3::<U>(value)
    }
}

#[cfg(feature = "unittests")]
impl AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<UnionHeapObject>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedClearedWeakValue) -> bool {
        CastTraitsImplUnion::<UnionHeapObject>::allow_from_maybe_object_cleared_weak_value(value)
    }
}

impl<T: Copy> AllowFrom<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<UnionHeapObject>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        CastTraitsImplUnion::<UnionHeapObject>::allow_from_read_only_tagged_3::<T>(value)
    }
}

#[cfg(feature = "unittests")]
impl AllowFrom<TaggedHeapObjectReadOnly, ReadOnly<HeapObject>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<UnionHeapObject>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObjectReadOnly) -> bool {
        CastTraitsImplUnion::<UnionHeapObject>::allow_from_maybe_object_heap_object_read_only(value)
    }
}

#[cfg(feature = "unittests")]
impl AllowFrom<TaggedSmi, Smi, (), (), false, (), (), (), ()> for CastTraitsImplUnion<UnionHeapObject> {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedSmi) -> bool {
        CastTraitsImplUnion::<UnionHeapObject>::allow_from_maybe_object_smi(value)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    AllowFrom<
        TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        Union<T, U>,
        V,
        (),
        false,
        (),
        (),
        (),
        (),
    > for CastTraitsImplUnion<UnionHeapObject>
{
    #[inline(always)]
    unsafe fn allow_from(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        CastTraitsImplUnion::<UnionHeapObject>::allow_from_union_tagged_7::<T, U, V>(value)
    }
}

impl<T: Copy> AllowFrom<TaggedWeak<Weak<T>>, Weak<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<UnionHeapObject>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedWeak<Weak<T>>) -> bool {
        CastTraitsImplUnion::<UnionHeapObject>::allow_from_weak_tagged_4::<T>(value)
    }
}

#[cfg(feature = "unittests")]
impl AllowFrom<TaggedHeapObjectWeak, Weak<HeapObject>, (), (), false, (), (), (), ()>
    for CastTraitsImplUnion<UnionHeapObject>
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObjectWeak) -> bool {
        CastTraitsImplUnion::<UnionHeapObject>::allow_from_maybe_object_heap_object_weak(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImplClearedWeakValue {
    pub _empty: u8,
}

impl CastTraitsImplClearedWeakValue {
    #[inline]
    pub unsafe fn allow_from<U: Copy>(value: Tagged<U>) -> bool { value.base.base.is_cleared() }

    #[inline]
    pub unsafe fn allow_from_read_only<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        value.base.base.base.is_cleared()
    }

    #[inline]
    pub unsafe fn allow_from_union_union_tagged<T: Copy>(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
        value.base.base.is_cleared()
    }

    #[inline]
    pub unsafe fn allow_from_union_tagged<U: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        value.base.is_cleared()
    }

    #[inline]
    pub unsafe fn allow_from_weak<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool { value.base.base.is_cleared() }
}

impl<U: Copy> AllowFrom<Tagged<U>, U, (), (), false, (), (), (), ()> for CastTraitsImplClearedWeakValue {
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<U>) -> bool { CastTraitsImplClearedWeakValue::allow_from::<U>(value) }
}

#[cfg(feature = "unittests")]
impl AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>
    for CastTraitsImplClearedWeakValue
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedClearedWeakValue) -> bool {
        CastTraitsImplClearedWeakValue::allow_from_cleared_weak_value(value)
    }
}

#[cfg(feature = "unittests")]
impl AllowFrom<TaggedHeapObject, HeapObject, (), (), false, (), (), (), ()> for CastTraitsImplClearedWeakValue {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool {
        CastTraitsImplClearedWeakValue::allow_from_heap_object(value)
    }
}

#[cfg(feature = "unittests")]
impl AllowFrom<TaggedObject, Object, (), (), false, (), (), (), ()> for CastTraitsImplClearedWeakValue {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsImplClearedWeakValue::allow_from_object(value) }
}

impl<T: Copy> AllowFrom<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, ReadOnly<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplClearedWeakValue
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        CastTraitsImplClearedWeakValue::allow_from_read_only::<T>(value)
    }
}

#[cfg(feature = "unittests")]
impl AllowFrom<TaggedHeapObjectReadOnly, ReadOnly<HeapObject>, (), (), false, (), (), (), ()>
    for CastTraitsImplClearedWeakValue
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObjectReadOnly) -> bool {
        CastTraitsImplClearedWeakValue::allow_from_heap_object_read_only(value)
    }
}

#[cfg(feature = "unittests")]
impl AllowFrom<TaggedSmi, Smi, (), (), false, (), (), (), ()> for CastTraitsImplClearedWeakValue {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedSmi) -> bool { CastTraitsImplClearedWeakValue::allow_from_smi(value) }
}

impl<T: Copy> AllowFrom<TaggedUnion<Union<T, ByteArray>>, Union<T, ByteArray>, (), (), false, (), (), (), ()>
    for CastTraitsImplClearedWeakValue
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
        CastTraitsImplClearedWeakValue::allow_from_union_union_tagged::<T>(value)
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
impl AllowFrom<TaggedSmiUnionFixedArray, Union<Smi, FixedArray>, (), (), false, (), (), (), ()>
    for CastTraitsImplClearedWeakValue
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedSmiUnionFixedArray) -> bool {
        CastTraitsImplClearedWeakValue::allow_from_smi_union(value)
    }
}

impl<T: Copy> AllowFrom<TaggedWeak<Weak<T>>, Weak<T>, (), (), false, (), (), (), ()>
    for CastTraitsImplClearedWeakValue
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedWeak<Weak<T>>) -> bool {
        CastTraitsImplClearedWeakValue::allow_from_weak::<T>(value)
    }
}

#[cfg(feature = "unittests")]
impl AllowFrom<TaggedHeapObjectWeak, Weak<HeapObject>, (), (), false, (), (), (), ()>
    for CastTraitsImplClearedWeakValue
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObjectWeak) -> bool {
        CastTraitsImplClearedWeakValue::allow_from_heap_object_weak(value)
    }
}

/// ReadOnly<T> is a strong predicate on T, so it is a plain CastTraits
/// specialization and goes through the primary CastTraitsImpl.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits<To> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<To>,
}

impl<T: Copy> CastTraits<ReadOnly<T>> {
    #[inline]
    pub unsafe fn allow_from<U: Copy>(value: TaggedObject) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        value.base.is_heap_object() && Self::allow_from_heap_object::<U>(unchecked_cast::<TaggedHeapObject>(value))
    }
}

impl<T: Copy, U: Copy> heap_layout::AllowFrom<TaggedObject, U> for CastTraits<ReadOnly<T>>
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraits::<ReadOnly<T>>::allow_from::<U>(value) }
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

impl heap_layout::AllowFrom<TaggedObject, ()> for CastTraitsObject {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsObject::allow_from(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsSmi {
    pub _empty: u8,
}

impl CastTraitsSmi {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { value.base.is_smi() }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { false }
}

impl heap_layout::AllowFrom<TaggedObject, ()> for CastTraitsSmi {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsSmi::allow_from(value) }
}

impl heap_layout::AllowFrom<TaggedHeapObject, ()> for CastTraitsSmi {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsSmi::allow_from_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsHeapObject {
    pub _empty: u8,
}

impl CastTraitsHeapObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { value.base.is_heap_object() }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { true }
}

impl heap_layout::AllowFrom<TaggedObject, ()> for CastTraitsHeapObject {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsHeapObject::allow_from(value) }
}

impl heap_layout::AllowFrom<TaggedHeapObject, ()> for CastTraitsHeapObject {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsHeapObject::allow_from_heap_object(value) }
}
