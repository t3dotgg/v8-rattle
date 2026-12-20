// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/casting.h

use std::marker::PhantomData;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::check;
use crate::src::builtins::builtins_intl::Deref;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::handles::handles;
use crate::src::handles::handles::{
    DirectHandle, Handle, is_direct_handle, is_direct_handle_2, is_direct_handle_in_state, is_direct_handle_union,
    unchecked_cast_direct_handle,
};
use crate::src::heap::heap_layout;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::mutable_page::MutablePage;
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
use crate::src::objects::module::{CastTraitsInState, InState, InState2, InState_2, Module, ModuleStatus};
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
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{
    ClearedWeakValue, ReadOnly, Tagged, TaggedClearedWeakValue, TaggedHeapObject, TaggedHeapObjectWeak, TaggedObject,
    TaggedReadOnly, TaggedSmi, TaggedUnion, TaggedUnionByteArray, TaggedUnionByteArrayWeakReadOnly,
    TaggedUnionByteArrayWeakUnion, TaggedUnionByteArrayWeakWeak, TaggedUnionFixedArrayWeakFixedArray,
    TaggedUnionFixedArrayWeakSmi, TaggedWeak, Weak, make_strong, make_strong_union,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::TemplateInfo;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{HeapObjectReference, JSAny, JSPrimitive, MaybeObject, Number, Union, Union3, Union4};
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::sandbox::outside_sandbox;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_objects::{
    WasmFuncRef, WasmImportData, WasmInstanceObject, WasmModuleObject, WasmNull, WasmObject, WasmTrustedInstanceData,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::objects::{casting, tagged};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::objects::casting::{
    is_fixed_array_union_fixed_array, is_fixed_array_union_fixed_array_2, is_fixed_array_union_js_any,
    is_fixed_array_union_js_primitive, is_fixed_array_union_maybe_object, is_fixed_array_union_smi,
    is_fixed_array_weak_fixed_array, is_fixed_array_weak_fixed_array_2, is_fixed_array_weak_maybe_object,
    is_fixed_array_weak_smi, is_heap_object_read_only_fixed_array, is_heap_object_weak_fixed_array,
    is_heap_object_weak_fixed_array_2, is_heap_object_weak_smi, is_heap_object_weak_smi_union,
    is_smi_union_fixed_array, is_smi_union_maybe_object, outside_sandbox_cast_tagged,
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
            .base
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
            .base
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
            .base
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
            .base
            .base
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
            .base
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
            .base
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
            .base
            .base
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
pub unsafe fn is_fixed_array<T: Copy, U: Copy, V: Copy>(value: TaggedUnionFixedArrayWeakFixedArray) -> bool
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
pub unsafe fn is_object_read_only<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
    CastTraitsImpl::allow_from_read_only_2(value)
}

#[inline]
pub unsafe fn is_object_union_2<T: Copy>(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
    CastTraitsImpl::allow_from_union_union_3(value)
}

#[inline]
pub unsafe fn is_object_union<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    CastTraitsImpl::allow_from_union_union_2::<T, U, V>(value)
}

#[inline]
pub unsafe fn is_object_weak<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
    CastTraitsImpl::<Object>::allow_from_weak_2(value)
}

#[inline]
pub unsafe fn is_smi_union<U: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    CastTraitsImpl::allow_from_union_tagged_3::<U>(value)
}

#[inline]
pub unsafe fn is_smi_weak<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
    CastTraitsImpl::<Smi>::allow_from_weak_2(value)
}

#[inline]
pub unsafe fn is_union_union_union<U: Copy, T: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
    value: TaggedUnion<U, T>,
) -> bool
where
    X: heap_layout::AllowFrom<T, Y>,
    Z: heap_layout::AllowFrom<T, T2>,
{
    CastTraitsImplUnion::<Union<V, W>>::allow_from_union::<_, _, X, Y, Z, T2>(value)
}

#[inline]
pub unsafe fn is_union<U: Copy, T: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(value: Tagged<U>) -> bool
where
    W: heap_layout::AllowFrom<TaggedHeapObject, X>,
    Y: heap_layout::AllowFrom<TaggedHeapObject, Z>,
{
    CastTraitsImplUnion::<Union<T, V>>::allow_from_tagged::<_, W, X, Y, Z>(value)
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
    CastTraitsImplUnion::<Union<U, V>>::allow_from_read_only::<_, W, X, Y, Z>(value)
}

#[inline]
pub unsafe fn is_union_heap_object_read_only<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    X: heap_layout::AllowFrom<TaggedHeapObject, Y>,
{
    CastTraitsImplUnion::<Union<T, U>>::allow_from_heap_object_read_only::<V, W, X, Y>(value)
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
pub unsafe fn is_union_union_union_4<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    W: heap_layout::AllowFrom<X, Y>,
    TaggedUnion<Union<Z, T2>, X>: New<usize>,
    CastTraitsByteArray: heap_layout::AllowFrom<X, ()>,
{
    CastTraitsImplUnion::<Union<V, ByteArray>>::allow_from_union_3::<T, U, W, X, Y, Z, T2>(value)
}

#[inline]
pub unsafe fn is_union_fixed_array_union_3<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnionFixedArrayWeakFixedArray,
) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    CastTraitsImplUnion::<Union<T, ByteArray>>::allow_from_fixed_array_union::<U, V>(value)
}

#[inline]
pub unsafe fn is_union_union_tagged_3<U: Copy, T: Copy, V: Copy, W: Copy, X: Copy>(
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
pub unsafe fn is_union_weak_3<T: Copy, U: Copy, V: Copy, W: Copy>(value: TaggedWeak<Weak<T>>) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
{
    CastTraitsImplUnion::<Union<U, ByteArray>>::allow_from_weak_2::<_, V, W>(value)
}

#[inline]
pub unsafe fn is_union_heap_object_weak_3<T: Copy, U: Copy, V: Copy>(value: TaggedHeapObjectWeak) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    CastTraitsImplUnion::<Union<T, ByteArray>>::allow_from_heap_object_weak::<U, V>(value)
}

#[inline]
pub unsafe fn is_union_2<U: Copy, T: Copy, V: Copy, W: Copy, X: Copy>(value: Tagged<U>) -> bool
where
    W: heap_layout::AllowFrom<TaggedHeapObject, X>,
{
    CastTraitsImplUnion::<Union<T, Weak<V>>>::allow_from_tagged_2::<_, W, X>(value)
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
    CastTraitsImplUnion::<Union<U, Weak<V>>>::allow_from_read_only_2::<_, W, X>(value)
}

#[inline]
pub unsafe fn is_union_heap_object_read_only_2<T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
{
    CastTraitsImplUnion::<Union<T, Weak<U>>>::allow_from_heap_object_read_only_2::<V, W>(value)
}

#[inline]
pub unsafe fn is_union_smi_2<T: Copy, U: Copy, V: Copy, W: Copy>(value: TaggedSmi) -> bool
where
    V: heap_layout::AllowFrom<TaggedObject, W>,
{
    CastTraitsImplUnion::<Union<T, Weak<U>>>::allow_from_smi_tagged_2::<V, W>(value)
}

#[inline]
pub unsafe fn is_union_union_union_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
    value: TaggedUnion<Union<T, U>, V>,
) -> bool
where
    Y: heap_layout::AllowFrom<V, Z>,
{
    CastTraitsImplUnion::<Union<W, Weak<X>>>::allow_from_union_3::<_, _, _, Y, Z>(value)
}

#[inline]
pub unsafe fn is_union_union_union_5<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    X: heap_layout::AllowFrom<TaggedHeapObject, Y>,
    T2: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplUnion::<Union<V, Weak<W>>>::allow_from_union_4::<T, U, X, Y, Z, T2>(value)
}

#[inline]
pub unsafe fn is_union_fixed_array_union_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedUnionFixedArrayWeakFixedArray,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplUnion::<Union<T, Weak<U>>>::allow_from_fixed_array_union::<V, W, X>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_union_union_tagged_2<U: Copy, T: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    W: heap_layout::AllowFrom<X, Y>,
    X: New<usize>,
    Z: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplUnion::<Union<T, Weak<V>>>::allow_from_tagged_union::<U, W, X, Y, Z>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_union_smi_union<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedUnionFixedArrayWeakSmi,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedObject, W>,
    X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplUnion::<Union<T, Weak<U>>>::allow_from_smi_union_tagged::<V, W, X>(value)
}

#[inline]
pub unsafe fn is_union_fixed_array_weak<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedUnionByteArrayWeakWeak,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplUnion::<Union<T, Weak<U>>>::allow_from_fixed_array_weak_tagged::<V, W, X>(value)
}

#[inline]
pub unsafe fn is_union_weak_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(value: TaggedWeak<Weak<T>>) -> bool
where
    W: heap_layout::AllowFrom<TaggedHeapObject, X>,
    Y: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplUnion::<Union<U, Weak<V>>>::allow_from_weak_2::<_, W, X, Y>(value)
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
    CastTraitsImplUnion::<Union<T, Weak<U>>>::allow_from_heap_object_weak::<V, W, X>(value)
}

#[inline]
pub unsafe fn is_union_union_union_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    W: heap_layout::AllowFrom<X, Y>,
    TaggedUnion<Union<Z, T2>, X>: New<usize>,
{
    CastTraitsImplUnion::<Union<Smi, V>>::allow_from_union_2::<T, U, W, X, Y, Z, T2>(value)
}

#[inline]
pub unsafe fn is_union_fixed_array_union<T: Copy, U: Copy, V: Copy>(value: TaggedUnionFixedArrayWeakFixedArray) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    CastTraitsImplUnion::<Union<Smi, T>>::allow_from_fixed_array_union_2::<U, V>(value)
}

#[inline]
pub unsafe fn is_union_union_tagged<U: Copy, T: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    V: heap_layout::AllowFrom<W, X>,
    W: New<usize>,
{
    CastTraitsImplUnion::<Union<Smi, T>>::allow_from_tagged_union_2::<U, V, W, X>(value)
}

#[inline]
pub unsafe fn is_union_weak<T: Copy, U: Copy, V: Copy, W: Copy>(value: TaggedWeak<Weak<T>>) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
{
    CastTraitsImplUnion::<Union<Smi, U>>::allow_from_weak::<_, V, W>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_union_heap_object_weak<T: Copy, U: Copy, V: Copy>(value: TaggedHeapObjectWeak) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, V>,
{
    CastTraitsImplUnion::<Union<Smi, T>>::allow_from_heap_object_weak_2::<U, V>(value)
}

#[inline]
pub unsafe fn is_js_any<U: Copy, T: Copy>(value: T) -> bool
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
    CastTraitsImplUnion::<JSAny>::allow_from_tagged_2::<U, _>(value)
}

#[inline]
pub unsafe fn is_js_any_union_union<T: Copy, U: Copy, V: Copy>(value: TaggedUnion<Union<T, U>, V>) -> bool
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
    CastTraitsImplUnion::<JSAny>::allow_from_union(value)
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
    CastTraitsImplUnion::<JSAny>::allow_from_tagged_union::<U, T>(value)
}

#[inline]
pub unsafe fn is_js_primitive<U: Copy, T: Copy>(value: T) -> bool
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
    CastTraitsImplUnion::<JSPrimitive>::allow_from_tagged_2::<U, _>(value)
}

#[inline]
pub unsafe fn is_js_primitive_union_union<T: Copy, U: Copy, V: Copy>(value: TaggedUnion<Union<T, U>, V>) -> bool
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
    CastTraitsImplUnion::<JSPrimitive>::allow_from_union(value)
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
    CastTraitsImplUnion::<JSPrimitive>::allow_from_tagged_union::<U, T>(value)
}

#[inline]
pub unsafe fn is_maybe_object<U: Copy, T: Copy>(value: T) -> bool
where
    CastTraitsSmi: heap_layout::AllowFrom<T, ()>,
    CastTraitsHeapObject: heap_layout::AllowFrom<T, ()>,
{
    CastTraitsImplUnion::<MaybeObject>::allow_from_tagged_2::<U, _>(value)
}

#[inline]
pub unsafe fn is_maybe_object_union_union<T: Copy, U: Copy, V: Copy>(value: TaggedUnion<Union<T, U>, V>) -> bool
where
    CastTraitsSmi: heap_layout::AllowFrom<V, ()>,
    CastTraitsHeapObject: heap_layout::AllowFrom<V, ()>,
{
    CastTraitsImplUnion::<MaybeObject>::allow_from(value)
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
    CastTraitsImplUnion::<MaybeObject>::allow_from_tagged_union::<U, T>(value)
}

#[inline]
pub unsafe fn is_smi_union_union<T: Copy, U: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    CastTraitsImplUnion::allow_from_union_5::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_smi_union_tagged<U: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    CastTraitsImplUnion::allow_from_tagged_union_3::<U>(value)
}

#[inline]
pub unsafe fn is_smi_union_weak<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
    CastTraitsImplUnion::allow_from_weak_3(value)
}

#[inline]
pub unsafe fn is_fixed_array_2<U: Copy>(value: Tagged<U>) -> bool {
    CastTraitsImplUnion::<Union<Weak<FixedArray>, ByteArray>>::allow_from_tagged_2(value)
}

#[inline]
pub unsafe fn is_fixed_array_read_only<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
    CastTraitsImplUnion::<Union<Weak<FixedArray>, ByteArray>>::allow_from_read_only_2(value)
}

#[inline]
pub unsafe fn is_fixed_array_union_union<T: Copy, U: Copy, V: Copy>(value: TaggedUnion<Union<T, U>, V>) -> bool
where
    CastTraitsByteArray: heap_layout::AllowFrom<V, ()>,
{
    CastTraitsImplUnion::<Union<Weak<FixedArray>, ByteArray>>::allow_from_union_2(value)
}

#[inline]
pub unsafe fn is_fixed_array_union_union_2<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    CastTraitsImplUnion::<Union<Weak<FixedArray>, ByteArray>>::allow_from_union_4::<T, U, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_fixed_array_union_tagged_2<U: Copy, T: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    CastTraitsByteArray: heap_layout::AllowFrom<T, ()>,
    T: New<usize>,
{
    CastTraitsImplUnion::<Union<Weak<FixedArray>, ByteArray>>::allow_from_tagged_union_2::<U, T>(value)
}

#[inline]
pub unsafe fn is_fixed_array_weak<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
    CastTraitsImplUnion::<Union<Weak<FixedArray>, ByteArray>>::allow_from_weak(value)
}

#[inline]
pub unsafe fn is_fixed_array_union_union_3<T: Copy, U: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    CastTraitsImplUnionFixedArrayWeak::allow_from_union_2::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_fixed_array_union_tagged<U: Copy>(
    value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    CastTraitsImplUnionFixedArrayWeak::allow_from_tagged_union_2::<U>(value)
}

#[inline]
pub unsafe fn is_fixed_array_weak_2<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
    CastTraitsImplUnionFixedArrayWeak::allow_from_weak(value)
}

#[inline]
pub unsafe fn is_weak_union<T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    W: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplWeak::<Weak<V>>::allow_from_union_union::<T, U, W>(value)
}

#[inline]
pub unsafe fn is_weak_fixed_array_union<T: Copy, U: Copy>(value: TaggedUnionFixedArrayWeakFixedArray) -> bool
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
pub unsafe fn is_weak_fixed_array_weak<T: Copy, U: Copy>(value: TaggedUnionByteArrayWeakWeak) -> bool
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
pub unsafe fn is_weak_heap_object<T: Copy, U: Copy>(value: TaggedHeapObjectWeak) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    CastTraitsImplWeak::<Weak<T>>::allow_from_heap_object::<U>(value)
}

rt::forward!(TaggedObject as handles::Is<AccessorPair, Object, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Object, TaggedObject, CastTraitsImpl<AccessorPair>, CastTraitsAccessorPair, (), false, (), CastTraitsAccessorPair, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<AllocationSite, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<AllocationSite>, CastTraitsAllocationSite, (), false, (), CastTraitsAllocationSite, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<ArrayBoilerplateDescription, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<ArrayBoilerplateDescription>, CastTraitsArrayBoilerplateDescription, (), false, (), CastTraitsArrayBoilerplateDescription, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<BigInt, T, (), (), (), (), (), (), false> for U
where
    CastTraitsBigInt: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<T, U, CastTraitsImpl<BigInt>, CastTraitsBigInt, (), false, (), CastTraitsBigInt, (), false, (), (), (), ()>(
            value,
        )
    }
}

impl<T: Copy, U: Copy> handles::Is<Boolean, T, (), (), (), (), (), (), false> for U
where
    CastTraitsBoolean: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            U,
            CastTraitsImpl<Boolean>,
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

impl<T: Copy, U: Copy> handles::Is<ByteArray, T, (), (), (), (), (), (), false> for U
where
    CastTraitsByteArray: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            U,
            CastTraitsImpl<ByteArray>,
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

impl<T: Copy, U: Copy> handles::Is<BytecodeArray, T, (), (), (), (), (), (), false> for U
where
    CastTraitsBytecodeArray: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            U,
            CastTraitsImpl<BytecodeArray>,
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

impl<T: Copy, U: Copy> handles::Is<ClearedWeakValue, T, (), (), (), (), (), (), false> for U
where
    CastTraitsImplClearedWeakValue: AllowFrom<Self, T, (), (), false, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<T, U, CastTraitsImplClearedWeakValue, (), (), false, (), (), (), false, (), (), (), ()>(value)
    }
}

impl<T: Copy, U: Copy> handles::Is<Code, T, (), (), (), (), (), (), false> for U
where
    CastTraitsCode: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<T, U, CastTraitsImpl<Code>, CastTraitsCode, (), false, (), CastTraitsCode, (), false, (), (), (), ()>(
            value,
        )
    }
}

rt::forward!(TaggedObject as handles::Is<ContextCell, Object, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Object, TaggedObject, CastTraitsImpl<ContextCell>, CastTraitsContextCell, (), false, (), CastTraitsContextCell, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<CppGCManaged<NativeModule>, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<CppGCManaged<NativeModule>>, CastTraitsCppGCManagedBase, (), false, (), CastTraitsCppGCManagedBase, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<DataHandler, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<DataHandler>, CastTraitsDataHandler, (), false, (), CastTraitsDataHandler, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<ExtendedMap, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<ExtendedMap>, CastTraitsExtendedMap, (), false, (), CastTraitsExtendedMap, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<ExternalOneByteString, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<ExternalOneByteString>, CastTraitsExternalOneByteString, (), false, (), CastTraitsExternalOneByteString, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<False, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<False>, CastTraitsFalse, (), false, (), CastTraitsFalse, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<FixedArray, T, (), (), (), (), (), (), false> for U
where
    CastTraitsFixedArray: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            U,
            CastTraitsImpl<FixedArray>,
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

rt::forward!(TaggedHeapObject as handles::Is<FreeSpace, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<FreeSpace>, CastTraitsFreeSpace, (), false, (), CastTraitsFreeSpace, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<HeapNumber, T, (), (), (), (), (), (), false> for U
where
    CastTraitsHeapNumber: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            U,
            CastTraitsImpl<HeapNumber>,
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

impl<T: Copy, U: Copy> handles::Is<HeapObject, T, (), (), (), (), (), (), false> for U
where
    CastTraitsHeapObject: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            U,
            CastTraitsImpl<HeapObject>,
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

rt::forward!(TaggedHeapObject as handles::Is<Hole, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<Hole>, CastTraitsHole, (), false, (), CastTraitsHole, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<InstructionStream, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<InstructionStream>, CastTraitsInstructionStream, (), false, (), CastTraitsInstructionStream, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<InternalizedString, T, (), (), (), (), (), (), false> for U
where
    CastTraitsInternalizedString: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            U,
            CastTraitsImpl<InternalizedString>,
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

rt::forward!(TaggedHeapObject as handles::Is<InterpreterData, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<InterpreterData>, CastTraitsInterpreterData, (), false, (), CastTraitsInterpreterData, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<JSArgumentsObject, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<JSArgumentsObject>, CastTraitsJSArgumentsObject, (), false, (), CastTraitsJSArgumentsObject, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<JSArray, T, (), (), (), (), (), (), false> for U
where
    CastTraitsJSArray: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            U,
            CastTraitsImpl<JSArray>,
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

impl<T: Copy, U: Copy> handles::Is<JSArrayBuffer, T, (), (), (), (), (), (), false> for U
where
    CastTraitsJSArrayBuffer: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            U,
            CastTraitsImpl<JSArrayBuffer>,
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

rt::forward!(TaggedHeapObject as handles::Is<JSArrayIterator, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<JSArrayIterator>, CastTraitsJSArrayIterator, (), false, (), CastTraitsJSArrayIterator, (), false, (), (), (), ()>);
rt::forward!(TaggedObject as handles::Is<JSBoundFunction, Object, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Object, TaggedObject, CastTraitsImpl<JSBoundFunction>, CastTraitsJSBoundFunction, (), false, (), CastTraitsJSBoundFunction, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<JSDate, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<JSDate>, CastTraitsJSDate, (), false, (), CastTraitsJSDate, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<JSFunction, T, (), (), (), (), (), (), false> for U
where
    CastTraitsJSFunction: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            U,
            CastTraitsImpl<JSFunction>,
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

rt::forward!(TaggedHeapObject as handles::Is<JSFunctionOrBoundFunctionOrWrappedFunction, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<JSFunctionOrBoundFunctionOrWrappedFunction>, CastTraitsJSFunctionOrBoundFunctionOrWrappedFunction, (), false, (), CastTraitsJSFunctionOrBoundFunctionOrWrappedFunction, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<JSGeneratorObject, T, (), (), (), (), (), (), false> for U
where
    CastTraitsJSGeneratorObject: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            U,
            CastTraitsImpl<JSGeneratorObject>,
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

rt::forward!(TaggedHeapObject as handles::Is<JSGlobalObject, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<JSGlobalObject>, CastTraitsJSGlobalObject, (), false, (), CastTraitsJSGlobalObject, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<JSGlobalProxy, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<JSGlobalProxy>, CastTraitsJSGlobalProxy, (), false, (), CastTraitsJSGlobalProxy, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<JSMap, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<JSMap>, CastTraitsJSMap, (), false, (), CastTraitsJSMap, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<JSMapIterator, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<JSMapIterator>, CastTraitsJSMapIterator, (), false, (), CastTraitsJSMapIterator, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<JSObject, T, (), (), (), (), (), (), false> for U
where
    CastTraitsJSObject: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            U,
            CastTraitsImpl<JSObject>,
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

rt::forward!(TaggedHeapObject as handles::Is<JSPrimitiveWrapper, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<JSPrimitiveWrapper>, CastTraitsJSPrimitiveWrapper, (), false, (), CastTraitsJSPrimitiveWrapper, (), false, (), (), (), ()>);
rt::forward!(TaggedObject as handles::Is<JSPromise, Object, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Object, TaggedObject, CastTraitsImpl<JSPromise>, CastTraitsJSPromise, (), false, (), CastTraitsJSPromise, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<JSProxy, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<JSProxy>, CastTraitsJSProxy, (), false, (), CastTraitsJSProxy, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<JSReceiver, T, (), (), (), (), (), (), false> for U
where
    CastTraitsJSReceiver: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            U,
            CastTraitsImpl<JSReceiver>,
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

rt::forward!(TaggedHeapObject as handles::Is<JSRegExp, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<JSRegExp>, CastTraitsJSRegExp, (), false, (), CastTraitsJSRegExp, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<JSSet, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<JSSet>, CastTraitsJSSet, (), false, (), CastTraitsJSSet, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<JSSetIterator, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<JSSetIterator>, CastTraitsJSSetIterator, (), false, (), CastTraitsJSSetIterator, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<JSTypedArray, T, (), (), (), (), (), (), false> for U
where
    CastTraitsJSTypedArray: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            U,
            CastTraitsImpl<JSTypedArray>,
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

rt::forward!(TaggedHeapObject as handles::Is<JSWeakMap, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<JSWeakMap>, CastTraitsJSWeakMap, (), false, (), CastTraitsJSWeakMap, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<JSWeakSet, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<JSWeakSet>, CastTraitsJSWeakSet, (), false, (), CastTraitsJSWeakSet, (), false, (), (), (), ()>);
rt::forward!(TaggedObject as handles::Is<JSWrappedFunction, Object, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Object, TaggedObject, CastTraitsImpl<JSWrappedFunction>, CastTraitsJSWrappedFunction, (), false, (), CastTraitsJSWrappedFunction, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<Map, T, (), (), (), (), (), (), false> for U
where
    CastTraitsMap: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<T, U, CastTraitsImpl<Map>, CastTraitsMap, (), false, (), CastTraitsMap, (), false, (), (), (), ()>(value)
    }
}

rt::forward!(TaggedObject as handles::Is<Module, Object, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Object, TaggedObject, CastTraitsImpl<Module>, CastTraitsModule, (), false, (), CastTraitsModule, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<Name, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<Name>, CastTraitsName, (), false, (), CastTraitsName, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<NativeContext, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<NativeContext>, CastTraitsNativeContext, (), false, (), CastTraitsNativeContext, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<Null, T, (), (), (), (), (), (), false> for U
where
    CastTraitsNull: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<T, U, CastTraitsImpl<Null>, CastTraitsNull, (), false, (), CastTraitsNull, (), false, (), (), (), ()>(
            value,
        )
    }
}

rt::forward!(TaggedObject as handles::Is<Object, Object, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Object, TaggedObject, CastTraitsImpl<Object>, CastTraitsObject, (), false, (), CastTraitsObject, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<ObjectBoilerplateDescription, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<ObjectBoilerplateDescription>, CastTraitsObjectBoilerplateDescription, (), false, (), CastTraitsObjectBoilerplateDescription, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<Oddball, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<Oddball>, CastTraitsOddball, (), false, (), CastTraitsOddball, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<OptimizedOut, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<OptimizedOut>, CastTraitsOptimizedOut, (), false, (), CastTraitsOptimizedOut, (), false, (), (), (), ()>);
rt::forward!(TaggedObject as handles::Is<PrototypeSharedClosureInfo, Object, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Object, TaggedObject, CastTraitsImpl<PrototypeSharedClosureInfo>, CastTraitsPrototypeSharedClosureInfo, (), false, (), CastTraitsPrototypeSharedClosureInfo, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy, V: Copy, W: Copy> handles::Is<ReadOnly<T>, U, W, (), (), (), (), (), false> for V
where
    CastTraitsReadOnly<ReadOnly<T>>: heap_layout::AllowFrom<Self, W>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            U,
            V,
            CastTraitsImpl<ReadOnly<T>>,
            CastTraitsReadOnly<ReadOnly<T>>,
            W,
            false,
            (),
            CastTraitsReadOnly<ReadOnly<T>>,
            W,
            false,
            (),
            (),
            (),
            (),
        >(value)
    }
}

impl<T: Copy, U: Copy> handles::Is<RegExpData, T, (), (), (), (), (), (), false> for U
where
    CastTraitsRegExpData: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            U,
            CastTraitsImpl<RegExpData>,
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

rt::forward!(TaggedHeapObject as handles::Is<RegExpDataWrapper, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<RegExpDataWrapper>, CastTraitsRegExpDataWrapper, (), false, (), CastTraitsRegExpDataWrapper, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<ScopeInfo, T, (), (), (), (), (), (), false> for U
where
    CastTraitsScopeInfo: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            U,
            CastTraitsImpl<ScopeInfo>,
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

impl<T: Copy, U: Copy> handles::Is<Script, T, (), (), (), (), (), (), false> for U
where
    CastTraitsScript: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<T, U, CastTraitsImpl<Script>, CastTraitsScript, (), false, (), CastTraitsScript, (), false, (), (), (), ()>(
            value,
        )
    }
}

rt::forward!(TaggedHeapObject as handles::Is<SeqOneByteString, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<SeqOneByteString>, CastTraitsSeqOneByteString, (), false, (), CastTraitsSeqOneByteString, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<SharedFunctionInfo, T, (), (), (), (), (), (), false> for U
where
    CastTraitsSharedFunctionInfo: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            U,
            CastTraitsImpl<SharedFunctionInfo>,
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

rt::forward!(TaggedObject as handles::Is<SlicedString, Object, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Object, TaggedObject, CastTraitsImpl<SlicedString>, CastTraitsSlicedString, (), false, (), CastTraitsSlicedString, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<Smi, T, (), (), (), (), (), (), false> for U
where
    CastTraitsSmi: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<T, U, CastTraitsImpl<Smi>, CastTraitsSmi, (), false, (), CastTraitsSmi, (), false, (), (), (), ()>(value)
    }
}

rt::forward!(TaggedHeapObject as handles::Is<SourceTextModule, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<SourceTextModule>, CastTraitsSourceTextModule, (), false, (), CastTraitsSourceTextModule, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<String, T, (), (), (), (), (), (), false> for U
where
    CastTraitsString: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<T, U, CastTraitsImpl<String>, CastTraitsString, (), false, (), CastTraitsString, (), false, (), (), (), ()>(
            value,
        )
    }
}

impl<T: Copy, U: Copy> handles::Is<Symbol, T, (), (), (), (), (), (), false> for U
where
    CastTraitsSymbol: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<T, U, CastTraitsImpl<Symbol>, CastTraitsSymbol, (), false, (), CastTraitsSymbol, (), false, (), (), (), ()>(
            value,
        )
    }
}

rt::forward!(TaggedHeapObject as handles::Is<TemplateInfo, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<TemplateInfo>, CastTraitsTemplateInfo, (), false, (), CastTraitsTemplateInfo, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<TheHole, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<TheHole>, CastTraitsTheHole, (), false, (), CastTraitsTheHole, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<ThinString, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<ThinString>, CastTraitsThinString, (), false, (), CastTraitsThinString, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<True, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<True>, CastTraitsTrue, (), false, (), CastTraitsTrue, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<TrustedByteArray, T, (), (), (), (), (), (), false> for U
where
    CastTraitsTrustedByteArray: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            U,
            CastTraitsImpl<TrustedByteArray>,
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

rt::forward!(TaggedObject as handles::Is<TrustedFixedArray, Object, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Object, TaggedObject, CastTraitsImpl<TrustedFixedArray>, CastTraitsTrustedFixedArray, (), false, (), CastTraitsTrustedFixedArray, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<Tuple2, T, (), (), (), (), (), (), false> for U
where
    CastTraitsTuple2: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<T, U, CastTraitsImpl<Tuple2>, CastTraitsTuple2, (), false, (), CastTraitsTuple2, (), false, (), (), (), ()>(
            value,
        )
    }
}

impl<T: Copy, U: Copy> handles::Is<Undefined, T, (), (), (), (), (), (), false> for U
where
    CastTraitsUndefined: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            U,
            CastTraitsImpl<Undefined>,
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

rt::forward!(TaggedUnion<Union<Smi, TrustedObject>, TaggedObject> as handles::Is<Union4<BytecodeArray, InterpreterData, Code, UncompiledDataWithPreparseData>, Union<Smi, TrustedObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Union<Smi, TrustedObject>, TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>, CastTraitsImplUnionBytecodeArray, (), (), false, (), (), (), false, (), (), (), ()>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    handles::Is<Union<T, U>, Object, V, W, X, Y, Z, T2, false> for TaggedObject
where
    V: AllowFrom<Self, Object, W, X, false, (), (), (), ()>,
    Y: AllowFrom<Self, Object, Z, T2, false, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<Object, TaggedObject, CastTraitsImplUnion<Union<T, U>>, (), (), false, (), V, W, false, X, Y, Z, T2>(value)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    handles::Is<Union<T, U>, HeapObject, V, W, X, Y, Z, T2, false> for TaggedHeapObject
where
    V: AllowFrom<Self, HeapObject, W, X, false, (), (), (), ()>,
    Y: AllowFrom<Self, HeapObject, Z, T2, false, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<HeapObject, TaggedHeapObject, CastTraitsImplUnion<Union<T, U>>, (), (), false, (), V, W, false, X, Y, Z, T2>(
            value,
        )
    }
}

impl<T: Copy> handles::Is<JSAny, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<T, Tagged<T>, CastTraitsImplUnion<JSAny>, (), (), false, (), (), (), false, (), (), (), ()>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TaggedClearedWeakValue as handles::Is<JSAny, ClearedWeakValue, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<ClearedWeakValue, TaggedClearedWeakValue, CastTraitsImplUnion<JSAny>, (), (), false, (), (), (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<JSAny, ReadOnly<T>, (), (), (), (), (), (), false> for TaggedReadOnly<ReadOnly<T>, U>
where
    CastTraitsImplUnion<JSAny>: AllowFrom<Self, ReadOnly<T>, (), (), false, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            ReadOnly<T>,
            TaggedReadOnly<ReadOnly<T>, U>,
            CastTraitsImplUnion<JSAny>,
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
rt::forward!(TaggedSmi as handles::Is<JSAny, Smi, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Smi, TaggedSmi, CastTraitsImplUnion<JSAny>, (), (), false, (), (), (), false, (), (), (), ()>);
rt::forward!(TaggedUnionByteArrayWeakUnion as handles::Is<JSAny, Union<FixedArray, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Union<FixedArray, Weak<ByteArray>>, TaggedUnionByteArrayWeakUnion, CastTraitsImplUnion<JSAny>, TaggedHeapObject, FixedArray, false, ByteArray, TaggedHeapObject, FixedArray, false, ByteArray, (), (), ()>);
rt::forward!(TaggedUnionByteArrayWeakReadOnly as handles::Is<JSAny, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, TaggedUnionByteArrayWeakReadOnly, CastTraitsImplUnion<JSAny>, TaggedHeapObject, ReadOnly<FixedArray>, false, ByteArray, TaggedHeapObject, ReadOnly<FixedArray>, false, ByteArray, (), (), ()>);
rt::forward!(TaggedUnionFixedArrayWeakSmi as handles::Is<JSAny, Union<Smi, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Union<Smi, Weak<FixedArray>>, TaggedUnionFixedArrayWeakSmi, CastTraitsImplUnion<JSAny>, TaggedObject, Smi, false, FixedArray, TaggedObject, Smi, false, FixedArray, (), (), ()>);

impl<T: Copy> handles::Is<JSAny, Union<Weak<FixedArray>, T>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            Union<Weak<FixedArray>, T>,
            TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            CastTraitsImplUnion<JSAny>,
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

impl<T: Copy> handles::Is<JSAny, Weak<T>, (), (), (), (), (), (), false> for TaggedWeak<Weak<T>> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<Weak<T>, TaggedWeak<Weak<T>>, CastTraitsImplUnion<JSAny>, (), (), false, (), (), (), false, (), (), (), ()>(
            value,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TaggedHeapObjectWeak as handles::Is<JSAny, Weak<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Weak<HeapObject>, TaggedHeapObjectWeak, CastTraitsImplUnion<JSAny>, (), (), false, (), (), (), false, (), (), (), ()>);

impl<T: Copy> handles::Is<JSPrimitive, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<T, Tagged<T>, CastTraitsImplUnion<JSPrimitive>, (), (), false, (), (), (), false, (), (), (), ()>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TaggedClearedWeakValue as handles::Is<JSPrimitive, ClearedWeakValue, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<ClearedWeakValue, TaggedClearedWeakValue, CastTraitsImplUnion<JSPrimitive>, (), (), false, (), (), (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<JSPrimitive, ReadOnly<T>, (), (), (), (), (), (), false>
    for TaggedReadOnly<ReadOnly<T>, U>
where
    CastTraitsImplUnion<JSPrimitive>: AllowFrom<Self, ReadOnly<T>, (), (), false, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            ReadOnly<T>,
            TaggedReadOnly<ReadOnly<T>, U>,
            CastTraitsImplUnion<JSPrimitive>,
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
rt::forward!(TaggedSmi as handles::Is<JSPrimitive, Smi, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Smi, TaggedSmi, CastTraitsImplUnion<JSPrimitive>, (), (), false, (), (), (), false, (), (), (), ()>);
rt::forward!(TaggedUnionByteArrayWeakUnion as handles::Is<JSPrimitive, Union<FixedArray, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Union<FixedArray, Weak<ByteArray>>, TaggedUnionByteArrayWeakUnion, CastTraitsImplUnion<JSPrimitive>, TaggedHeapObject, FixedArray, false, ByteArray, TaggedHeapObject, FixedArray, false, ByteArray, (), (), ()>);
rt::forward!(TaggedUnionByteArrayWeakReadOnly as handles::Is<JSPrimitive, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, TaggedUnionByteArrayWeakReadOnly, CastTraitsImplUnion<JSPrimitive>, TaggedHeapObject, ReadOnly<FixedArray>, false, ByteArray, TaggedHeapObject, ReadOnly<FixedArray>, false, ByteArray, (), (), ()>);
rt::forward!(TaggedUnionFixedArrayWeakSmi as handles::Is<JSPrimitive, Union<Smi, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Union<Smi, Weak<FixedArray>>, TaggedUnionFixedArrayWeakSmi, CastTraitsImplUnion<JSPrimitive>, TaggedObject, Smi, false, FixedArray, TaggedObject, Smi, false, FixedArray, (), (), ()>);

impl<T: Copy> handles::Is<JSPrimitive, Union<Weak<FixedArray>, T>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            Union<Weak<FixedArray>, T>,
            TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            CastTraitsImplUnion<JSPrimitive>,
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

impl<T: Copy> handles::Is<JSPrimitive, Weak<T>, (), (), (), (), (), (), false> for TaggedWeak<Weak<T>> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            Weak<T>,
            TaggedWeak<Weak<T>>,
            CastTraitsImplUnion<JSPrimitive>,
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
rt::forward!(TaggedHeapObjectWeak as handles::Is<JSPrimitive, Weak<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Weak<HeapObject>, TaggedHeapObjectWeak, CastTraitsImplUnion<JSPrimitive>, (), (), false, (), (), (), false, (), (), (), ()>);

impl<T: Copy> handles::Is<MaybeObject, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<T, Tagged<T>, CastTraitsImplUnion<MaybeObject>, (), (), false, (), (), (), false, (), (), (), ()>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TaggedClearedWeakValue as handles::Is<MaybeObject, ClearedWeakValue, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<ClearedWeakValue, TaggedClearedWeakValue, CastTraitsImplUnion<MaybeObject>, (), (), false, (), (), (), false, (), (), (), ()>);

impl<T: Copy, U: Copy> handles::Is<MaybeObject, ReadOnly<T>, (), (), (), (), (), (), false>
    for TaggedReadOnly<ReadOnly<T>, U>
where
    CastTraitsImplUnion<MaybeObject>: AllowFrom<Self, ReadOnly<T>, (), (), false, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            ReadOnly<T>,
            TaggedReadOnly<ReadOnly<T>, U>,
            CastTraitsImplUnion<MaybeObject>,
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
rt::forward!(TaggedSmi as handles::Is<MaybeObject, Smi, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Smi, TaggedSmi, CastTraitsImplUnion<MaybeObject>, (), (), false, (), (), (), false, (), (), (), ()>);
rt::forward!(TaggedUnionByteArrayWeakUnion as handles::Is<MaybeObject, Union<FixedArray, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Union<FixedArray, Weak<ByteArray>>, TaggedUnionByteArrayWeakUnion, CastTraitsImplUnion<MaybeObject>, FixedArray, (), false, (), FixedArray, (), false, (), (), (), ()>);
rt::forward!(TaggedUnionByteArrayWeakReadOnly as handles::Is<MaybeObject, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, TaggedUnionByteArrayWeakReadOnly, CastTraitsImplUnion<MaybeObject>, ReadOnly<FixedArray>, (), false, (), ReadOnly<FixedArray>, (), false, (), (), (), ()>);
rt::forward!(TaggedUnionByteArray as handles::Is<MaybeObject, Union<Weak<FixedArray>, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Union<Weak<FixedArray>, ByteArray>, TaggedUnionByteArray, CastTraitsImplUnion<MaybeObject>, FixedArray, (), false, (), FixedArray, (), false, (), (), (), ()>);

impl<T: Copy> handles::Is<MaybeObject, Weak<T>, (), (), (), (), (), (), false> for TaggedWeak<Weak<T>> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            Weak<T>,
            TaggedWeak<Weak<T>>,
            CastTraitsImplUnion<MaybeObject>,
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
rt::forward!(TaggedHeapObjectWeak as handles::Is<MaybeObject, Weak<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Weak<HeapObject>, TaggedHeapObjectWeak, CastTraitsImplUnion<MaybeObject>, (), (), false, (), (), (), false, (), (), (), ()>);

impl<T: Copy> handles::Is<Union<Weak<FixedArray>, Weak<ByteArray>>, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<
            T,
            Tagged<T>,
            CastTraitsImplUnionFixedArrayWeak,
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

rt::forward!(TaggedClearedWeakValue as handles::Is<Union<Weak<FixedArray>, Weak<ByteArray>>, ClearedWeakValue, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<ClearedWeakValue, TaggedClearedWeakValue, CastTraitsImplUnionFixedArrayWeak, (), (), false, (), CastTraitsImplWeak<Weak<FixedArray>>, (), true, (), CastTraitsImplWeak<Weak<ByteArray>>, (), ()>);
rt::forward!(TaggedReadOnly<ReadOnly<ByteArray>, Tagged<ByteArray>> as handles::Is<Union<Weak<FixedArray>, Weak<ByteArray>>, ReadOnly<ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<ReadOnly<ByteArray>, TaggedReadOnly<ReadOnly<ByteArray>, Tagged<ByteArray>>, CastTraitsImplUnionFixedArrayWeak, (), (), false, (), CastTraitsImplWeak<Weak<FixedArray>>, (), false, (), CastTraitsImplWeak<Weak<ByteArray>>, (), ()>);
rt::forward!(TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>> as handles::Is<Union<Weak<FixedArray>, Weak<ByteArray>>, ReadOnly<FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<ReadOnly<FixedArray>, TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>>, CastTraitsImplUnionFixedArrayWeak, (), (), false, (), CastTraitsImplWeak<Weak<FixedArray>>, (), false, (), CastTraitsImplWeak<Weak<ByteArray>>, (), ()>);
rt::forward!(TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject> as handles::Is<Union<Weak<FixedArray>, Weak<ByteArray>>, ReadOnly<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<ReadOnly<HeapObject>, TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>, CastTraitsImplUnionFixedArrayWeak, (), (), false, (), CastTraitsImplWeak<Weak<FixedArray>>, (), false, (), CastTraitsImplWeak<Weak<ByteArray>>, (), ()>);
rt::forward!(TaggedSmi as handles::Is<Union<Weak<FixedArray>, Weak<ByteArray>>, Smi, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Smi, TaggedSmi, CastTraitsImplUnionFixedArrayWeak, (), (), false, (), CastTraitsImplWeak<Weak<FixedArray>>, (), false, (), CastTraitsImplWeak<Weak<ByteArray>>, (), ()>);
rt::forward!(TaggedUnion<Union<FixedArray, ByteArray>> as handles::Is<Union<Weak<FixedArray>, Weak<ByteArray>>, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Union<FixedArray, ByteArray>, TaggedUnion<Union<FixedArray, ByteArray>>, CastTraitsImplUnionFixedArrayWeak, (), (), false, (), CastTraitsImplWeak<Weak<FixedArray>>, (), false, (), CastTraitsImplWeak<Weak<ByteArray>>, (), ()>);
rt::forward!(TaggedUnion<Union<ReadOnly<FixedArray>, ByteArray>> as handles::Is<Union<Weak<FixedArray>, Weak<ByteArray>>, Union<ReadOnly<FixedArray>, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Union<ReadOnly<FixedArray>, ByteArray>, TaggedUnion<Union<ReadOnly<FixedArray>, ByteArray>>, CastTraitsImplUnionFixedArrayWeak, (), (), false, (), CastTraitsImplWeak<Weak<FixedArray>>, (), false, (), CastTraitsImplWeak<Weak<ByteArray>>, (), ()>);
rt::forward!(TaggedUnion<Union<Smi, FixedArray>, TaggedObject> as handles::Is<Union<Weak<FixedArray>, Weak<ByteArray>>, Union<Smi, FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Union<Smi, FixedArray>, TaggedUnion<Union<Smi, FixedArray>, TaggedObject>, CastTraitsImplUnionFixedArrayWeak, (), (), false, (), CastTraitsImplWeak<Weak<FixedArray>>, (), false, (), CastTraitsImplWeak<Weak<ByteArray>>, (), ()>);
rt::forward!(TaggedObject as handles::Is<WasmFuncRef, Object, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Object, TaggedObject, CastTraitsImpl<WasmFuncRef>, CastTraitsWasmFuncRef, (), false, (), CastTraitsWasmFuncRef, (), false, (), (), (), ()>);
rt::forward!(TaggedObject as handles::Is<WasmImportData, Object, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Object, TaggedObject, CastTraitsImpl<WasmImportData>, CastTraitsWasmImportData, (), false, (), CastTraitsWasmImportData, (), false, (), (), (), ()>);
rt::forward!(TaggedObject as handles::Is<WasmInstanceObject, Object, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Object, TaggedObject, CastTraitsImpl<WasmInstanceObject>, CastTraitsWasmInstanceObject, (), false, (), CastTraitsWasmInstanceObject, (), false, (), (), (), ()>);
rt::forward!(TaggedObject as handles::Is<WasmModuleObject, Object, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<Object, TaggedObject, CastTraitsImpl<WasmModuleObject>, CastTraitsWasmModuleObject, (), false, (), CastTraitsWasmModuleObject, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<WasmNull, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<WasmNull>, CastTraitsWasmNull, (), false, (), CastTraitsWasmNull, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<WasmObject, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<WasmObject>, CastTraitsWasmObject, (), false, (), CastTraitsWasmObject, (), false, (), (), (), ()>);
rt::forward!(TaggedHeapObject as handles::Is<WasmTrustedInstanceData, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is::<HeapObject, TaggedHeapObject, CastTraitsImpl<WasmTrustedInstanceData>, CastTraitsWasmTrustedInstanceData, (), false, (), CastTraitsWasmTrustedInstanceData, (), false, (), (), (), ()>);

impl<T: Copy, U: Copy, V: Copy, const N: bool> handles::Is<Weak<T>, U, (), (), (), (), (), (), N> for V {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is::<U, V, CastTraitsImplWeak<Weak<T>>, (), (), N, (), (), (), N, (), (), (), ()>(value)
    }
}

rt::forward!(TaggedUnion<Union3<Code, BytecodeArray, Undefined>> as handles::Is<Union<Code, BytecodeArray>, Union3<Code, BytecodeArray, Undefined>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union::<Union3<Code, BytecodeArray, Undefined>, TaggedHeapObject, Code, BytecodeArray, CastTraitsCode, (), CastTraitsBytecodeArray, ()>);
rt::forward!(TaggedUnion<Union<FixedArray, ByteArray>> as handles::Is<Union<FixedArray, ByteArray>, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union::<Union<FixedArray, ByteArray>, TaggedHeapObject, FixedArray, ByteArray, CastTraitsFixedArray, (), CastTraitsByteArray, ()>);
rt::forward!(TaggedUnion<Union<ReadOnly<FixedArray>, ByteArray>> as handles::Is<Union<FixedArray, ByteArray>, Union<ReadOnly<FixedArray>, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union::<Union<ReadOnly<FixedArray>, ByteArray>, TaggedHeapObject, FixedArray, ByteArray, CastTraitsFixedArray, (), CastTraitsByteArray, ()>);
rt::forward!(TaggedUnion<Union<Smi, FixedArray>, TaggedObject> as handles::Is<Union<FixedArray, ByteArray>, Union<Smi, FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union::<Union<Smi, FixedArray>, TaggedObject, FixedArray, ByteArray, CastTraitsFixedArray, (), CastTraitsByteArray, ()>);
rt::forward!(TaggedUnion<Union<FixedArray, ByteArray>> as handles::Is<Union<ReadOnly<FixedArray>, ByteArray>, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union::<Union<FixedArray, ByteArray>, TaggedHeapObject, ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, CastTraitsByteArray, ()>);
rt::forward!(TaggedUnion<Union<ReadOnly<FixedArray>, ByteArray>> as handles::Is<Union<ReadOnly<FixedArray>, ByteArray>, Union<ReadOnly<FixedArray>, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union::<Union<ReadOnly<FixedArray>, ByteArray>, TaggedHeapObject, ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, CastTraitsByteArray, ()>);
rt::forward!(TaggedUnion<Union<Smi, FixedArray>, TaggedObject> as handles::Is<Union<ReadOnly<FixedArray>, ByteArray>, Union<Smi, FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union::<Union<Smi, FixedArray>, TaggedObject, ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, CastTraitsByteArray, ()>);
rt::forward!(TaggedUnion<Union<FixedArray, ByteArray>> as handles::Is<Union<Smi, FixedArray>, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union::<Union<FixedArray, ByteArray>, TaggedHeapObject, Smi, FixedArray, CastTraitsSmi, (), CastTraitsFixedArray, ()>);
rt::forward!(TaggedUnion<Union<ReadOnly<FixedArray>, ByteArray>> as handles::Is<Union<Smi, FixedArray>, Union<ReadOnly<FixedArray>, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union::<Union<ReadOnly<FixedArray>, ByteArray>, TaggedHeapObject, Smi, FixedArray, CastTraitsSmi, (), CastTraitsFixedArray, ()>);
rt::forward!(TaggedUnion<Union<Smi, FixedArray>, TaggedObject> as handles::Is<Union<Smi, FixedArray>, Union<Smi, FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union::<Union<Smi, FixedArray>, TaggedObject, Smi, FixedArray, CastTraitsSmi, (), CastTraitsFixedArray, ()>);
rt::forward!(TaggedUnion<Union<FixedArray, ByteArray>> as handles::Is<Number, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union::<Union<FixedArray, ByteArray>, TaggedHeapObject, Smi, HeapNumber, CastTraitsSmi, (), CastTraitsHeapNumber, ()>);
rt::forward!(TaggedUnion<Union<ReadOnly<FixedArray>, ByteArray>> as handles::Is<Number, Union<ReadOnly<FixedArray>, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union::<Union<ReadOnly<FixedArray>, ByteArray>, TaggedHeapObject, Smi, HeapNumber, CastTraitsSmi, (), CastTraitsHeapNumber, ()>);
rt::forward!(TaggedUnion<Union<Smi, FixedArray>, TaggedObject> as handles::Is<Number, Union<Smi, FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union::<Union<Smi, FixedArray>, TaggedObject, Smi, HeapNumber, CastTraitsSmi, (), CastTraitsHeapNumber, ()>);
rt::forward!(TaggedUnion<Union<FixedArray, ByteArray>> as handles::Is<Union<Smi, ReadOnly<FixedArray>>, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union::<Union<FixedArray, ByteArray>, TaggedHeapObject, Smi, ReadOnly<FixedArray>, CastTraitsSmi, (), CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(TaggedUnion<Union<ReadOnly<FixedArray>, ByteArray>> as handles::Is<Union<Smi, ReadOnly<FixedArray>>, Union<ReadOnly<FixedArray>, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union::<Union<ReadOnly<FixedArray>, ByteArray>, TaggedHeapObject, Smi, ReadOnly<FixedArray>, CastTraitsSmi, (), CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(TaggedUnion<Union<Smi, FixedArray>, TaggedObject> as handles::Is<Union<Smi, ReadOnly<FixedArray>>, Union<Smi, FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union::<Union<Smi, FixedArray>, TaggedObject, Smi, ReadOnly<FixedArray>, CastTraitsSmi, (), CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);

impl<T: Copy> handles::Is<Union<FixedArray, ByteArray>, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union::<T, FixedArray, ByteArray, CastTraitsFixedArray, (), CastTraitsByteArray, ()>(value)
    }
}

impl<T: Copy> handles::Is<Union<ReadOnly<FixedArray>, ByteArray>, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union::<
            T,
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraitsReadOnly<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            CastTraitsByteArray,
            (),
        >(value)
    }
}

impl<T: Copy> handles::Is<Union<Smi, FixedArray>, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union::<T, Smi, FixedArray, CastTraitsSmi, (), CastTraitsFixedArray, ()>(value)
    }
}

impl<T: Copy> handles::Is<Number, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union::<T, Smi, HeapNumber, CastTraitsSmi, (), CastTraitsHeapNumber, ()>(value)
    }
}

impl<T: Copy> handles::Is<Union<Smi, ReadOnly<FixedArray>>, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union::<
            T,
            Smi,
            ReadOnly<FixedArray>,
            CastTraitsSmi,
            (),
            CastTraitsReadOnly<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
        >(value)
    }
}

rt::forward!(TaggedClearedWeakValue as handles::Is<Union<FixedArray, ByteArray>, ClearedWeakValue, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_cleared_weak_value::<FixedArray, ByteArray>);
rt::forward!(TaggedClearedWeakValue as handles::Is<Union<ReadOnly<FixedArray>, ByteArray>, ClearedWeakValue, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_cleared_weak_value::<ReadOnly<FixedArray>, ByteArray>);
rt::forward!(TaggedClearedWeakValue as handles::Is<Union<Smi, FixedArray>, ClearedWeakValue, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_cleared_weak_value::<Smi, FixedArray>);
rt::forward!(TaggedClearedWeakValue as handles::Is<Number, ClearedWeakValue, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_cleared_weak_value::<Smi, HeapNumber>);
rt::forward!(TaggedClearedWeakValue as handles::Is<Union<Smi, ReadOnly<FixedArray>>, ClearedWeakValue, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_cleared_weak_value::<Smi, ReadOnly<FixedArray>>);
rt::forward!(TaggedReadOnly<ReadOnly<ByteArray>, Tagged<ByteArray>> as handles::Is<Union<FixedArray, ByteArray>, ReadOnly<ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_read_only::<ByteArray, FixedArray, ByteArray, CastTraitsFixedArray, (), CastTraitsByteArray, ()>);
rt::forward!(TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>> as handles::Is<Union<FixedArray, ByteArray>, ReadOnly<FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_read_only::<FixedArray, FixedArray, ByteArray, CastTraitsFixedArray, (), CastTraitsByteArray, ()>);
rt::forward!(TaggedReadOnly<ReadOnly<ByteArray>, Tagged<ByteArray>> as handles::Is<Union<ReadOnly<FixedArray>, ByteArray>, ReadOnly<ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_read_only::<ByteArray, ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, CastTraitsByteArray, ()>);
rt::forward!(TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>> as handles::Is<Union<ReadOnly<FixedArray>, ByteArray>, ReadOnly<FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_read_only::<FixedArray, ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, CastTraitsByteArray, ()>);
rt::forward!(TaggedReadOnly<ReadOnly<ByteArray>, Tagged<ByteArray>> as handles::Is<Union<Smi, FixedArray>, ReadOnly<ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_read_only::<ByteArray, Smi, FixedArray, CastTraitsSmi, (), CastTraitsFixedArray, ()>);
rt::forward!(TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>> as handles::Is<Union<Smi, FixedArray>, ReadOnly<FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_read_only::<FixedArray, Smi, FixedArray, CastTraitsSmi, (), CastTraitsFixedArray, ()>);
rt::forward!(TaggedReadOnly<ReadOnly<ByteArray>, Tagged<ByteArray>> as handles::Is<Number, ReadOnly<ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_read_only::<ByteArray, Smi, HeapNumber, CastTraitsSmi, (), CastTraitsHeapNumber, ()>);
rt::forward!(TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>> as handles::Is<Number, ReadOnly<FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_read_only::<FixedArray, Smi, HeapNumber, CastTraitsSmi, (), CastTraitsHeapNumber, ()>);
rt::forward!(TaggedReadOnly<ReadOnly<ByteArray>, Tagged<ByteArray>> as handles::Is<Union<Smi, ReadOnly<FixedArray>>, ReadOnly<ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_read_only::<ByteArray, Smi, ReadOnly<FixedArray>, CastTraitsSmi, (), CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>> as handles::Is<Union<Smi, ReadOnly<FixedArray>>, ReadOnly<FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_read_only::<FixedArray, Smi, ReadOnly<FixedArray>, CastTraitsSmi, (), CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject> as handles::Is<Union<FixedArray, ByteArray>, ReadOnly<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_heap_object_read_only::<FixedArray, ByteArray, CastTraitsFixedArray, (), CastTraitsByteArray, ()>);
rt::forward!(TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject> as handles::Is<Union<ReadOnly<FixedArray>, ByteArray>, ReadOnly<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_heap_object_read_only::<ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, CastTraitsByteArray, ()>);
rt::forward!(TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject> as handles::Is<Union<Smi, FixedArray>, ReadOnly<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_heap_object_read_only::<Smi, FixedArray, CastTraitsSmi, (), CastTraitsFixedArray, ()>);
rt::forward!(TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject> as handles::Is<Number, ReadOnly<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_heap_object_read_only::<Smi, HeapNumber, CastTraitsSmi, (), CastTraitsHeapNumber, ()>);
rt::forward!(TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject> as handles::Is<Union<Smi, ReadOnly<FixedArray>>, ReadOnly<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_heap_object_read_only::<Smi, ReadOnly<FixedArray>, CastTraitsSmi, (), CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(TaggedSmi as handles::Is<Union<FixedArray, ByteArray>, Smi, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_smi::<FixedArray, ByteArray, CastTraitsFixedArray, (), CastTraitsByteArray, ()>);
rt::forward!(TaggedSmi as handles::Is<Union<ReadOnly<FixedArray>, ByteArray>, Smi, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_smi::<ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, CastTraitsByteArray, ()>);
rt::forward!(TaggedSmi as handles::Is<Union<Smi, FixedArray>, Smi, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_smi::<Smi, FixedArray, CastTraitsSmi, (), CastTraitsFixedArray, ()>);
rt::forward!(TaggedSmi as handles::Is<Number, Smi, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_smi::<Smi, HeapNumber, CastTraitsSmi, (), CastTraitsHeapNumber, ()>);
rt::forward!(TaggedSmi as handles::Is<Union<Smi, ReadOnly<FixedArray>>, Smi, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_smi::<Smi, ReadOnly<FixedArray>, CastTraitsSmi, (), CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(TaggedUnionByteArrayWeakUnion as handles::Is<Union<FixedArray, ByteArray>, Union<FixedArray, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_4::<FixedArray, Weak<ByteArray>, FixedArray, CastTraitsFixedArray, TaggedHeapObject, (), FixedArray, ByteArray>);
rt::forward!(TaggedUnionByteArrayWeakReadOnly as handles::Is<Union<FixedArray, ByteArray>, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_4::<ReadOnly<FixedArray>, Weak<ByteArray>, FixedArray, CastTraitsFixedArray, TaggedHeapObject, (), ReadOnly<FixedArray>, ByteArray>);
rt::forward!(TaggedUnionFixedArrayWeakSmi as handles::Is<Union<FixedArray, ByteArray>, Union<Smi, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_4::<Smi, Weak<FixedArray>, FixedArray, CastTraitsFixedArray, TaggedObject, (), Smi, FixedArray>);

impl<T: Copy> handles::Is<Union<FixedArray, ByteArray>, Union<Weak<FixedArray>, T>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_4::<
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

rt::forward!(TaggedUnionByteArrayWeakUnion as handles::Is<Union<ReadOnly<FixedArray>, ByteArray>, Union<FixedArray, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_4::<FixedArray, Weak<ByteArray>, ReadOnly<FixedArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedHeapObject, CastTraitsFixedArray, FixedArray, ByteArray>);
rt::forward!(TaggedUnionByteArrayWeakReadOnly as handles::Is<Union<ReadOnly<FixedArray>, ByteArray>, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_4::<ReadOnly<FixedArray>, Weak<ByteArray>, ReadOnly<FixedArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedHeapObject, CastTraitsFixedArray, ReadOnly<FixedArray>, ByteArray>);
rt::forward!(TaggedUnionFixedArrayWeakSmi as handles::Is<Union<ReadOnly<FixedArray>, ByteArray>, Union<Smi, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_4::<Smi, Weak<FixedArray>, ReadOnly<FixedArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedObject, CastTraitsFixedArray, Smi, FixedArray>);

impl<T: Copy>
    handles::Is<Union<ReadOnly<FixedArray>, ByteArray>, Union<Weak<FixedArray>, T>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_4::<
            Weak<FixedArray>,
            T,
            ReadOnly<FixedArray>,
            CastTraitsReadOnly<ReadOnly<FixedArray>>,
            TaggedHeapObject,
            CastTraitsFixedArray,
            FixedArray,
            ByteArray,
        >(value)
    }
}

rt::forward!(TaggedUnionFixedArrayWeakFixedArray as handles::Is<Union<FixedArray, ByteArray>, Union<FixedArray, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_fixed_array_union_3::<FixedArray, CastTraitsFixedArray, ()>);
rt::forward!(TaggedUnionFixedArrayWeakFixedArray as handles::Is<Union<ReadOnly<FixedArray>, ByteArray>, Union<FixedArray, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_fixed_array_union_3::<ReadOnly<FixedArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<Union<FixedArray, ByteArray>, HeapObjectReference, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_tagged_3::<HeapObjectReference, FixedArray, CastTraitsFixedArray, TaggedHeapObject, ()>);
rt::forward!(TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<Union<FixedArray, ByteArray>, MaybeObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_tagged_3::<MaybeObject, FixedArray, CastTraitsFixedArray, TaggedObject, ()>);
rt::forward!(TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<Union<ReadOnly<FixedArray>, ByteArray>, HeapObjectReference, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_tagged_3::<HeapObjectReference, ReadOnly<FixedArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedHeapObject, CastTraitsFixedArray>);
rt::forward!(TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<Union<ReadOnly<FixedArray>, ByteArray>, MaybeObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_tagged_3::<MaybeObject, ReadOnly<FixedArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedObject, CastTraitsFixedArray>);

impl<T: Copy> handles::Is<Union<FixedArray, ByteArray>, Weak<T>, (), (), (), (), (), (), false>
    for TaggedWeak<Weak<T>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_weak_3::<T, FixedArray, CastTraitsFixedArray, ()>(value) }
}

impl<T: Copy> handles::Is<Union<ReadOnly<FixedArray>, ByteArray>, Weak<T>, (), (), (), (), (), (), false>
    for TaggedWeak<Weak<T>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_weak_3::<T, ReadOnly<FixedArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>(
            value,
        )
    }
}

rt::forward!(TaggedHeapObjectWeak as handles::Is<Union<FixedArray, ByteArray>, Weak<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_heap_object_weak_3::<FixedArray, CastTraitsFixedArray, ()>);
rt::forward!(TaggedHeapObjectWeak as handles::Is<Union<ReadOnly<FixedArray>, ByteArray>, Weak<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_heap_object_weak_3::<ReadOnly<FixedArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);

impl<T: Copy, U: Copy> handles::Is<Union<FixedArray, Weak<T>>, U, (), (), (), (), (), (), false> for Tagged<U> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_2::<U, FixedArray, T, CastTraitsFixedArray, ()>(value) }
}

impl<T: Copy> handles::Is<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, T, (), (), (), (), (), (), false>
    for Tagged<T>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_2::<T, ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>(
            value,
        )
    }
}

impl<T: Copy> handles::Is<Union<Smi, Weak<FixedArray>>, T, (), (), (), (), (), (), false> for Tagged<T> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_2::<T, Smi, FixedArray, CastTraitsSmi, ()>(value) }
}

impl<T: Copy> handles::Is<Union<FixedArray, Weak<T>>, ClearedWeakValue, (), (), (), (), (), (), false>
    for TaggedClearedWeakValue
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_cleared_weak_value_2::<FixedArray, T>(value) }
}

rt::forward!(TaggedClearedWeakValue as handles::Is<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, ClearedWeakValue, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_cleared_weak_value_2::<ReadOnly<FixedArray>, ByteArray>);
rt::forward!(TaggedClearedWeakValue as handles::Is<Union<Smi, Weak<FixedArray>>, ClearedWeakValue, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_cleared_weak_value_2::<Smi, FixedArray>);

impl<T: Copy> handles::Is<Union<FixedArray, Weak<T>>, ReadOnly<ByteArray>, (), (), (), (), (), (), false>
    for TaggedReadOnly<ReadOnly<ByteArray>, Tagged<ByteArray>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_read_only_2::<ByteArray, FixedArray, T, CastTraitsFixedArray, ()>(value)
    }
}

impl<T: Copy> handles::Is<Union<FixedArray, Weak<T>>, ReadOnly<FixedArray>, (), (), (), (), (), (), false>
    for TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_read_only_2::<FixedArray, FixedArray, T, CastTraitsFixedArray, ()>(value)
    }
}

rt::forward!(TaggedReadOnly<ReadOnly<ByteArray>, Tagged<ByteArray>> as handles::Is<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, ReadOnly<ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_read_only_2::<ByteArray, ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>> as handles::Is<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, ReadOnly<FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_read_only_2::<FixedArray, ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(TaggedReadOnly<ReadOnly<ByteArray>, Tagged<ByteArray>> as handles::Is<Union<Smi, Weak<FixedArray>>, ReadOnly<ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_read_only_2::<ByteArray, Smi, FixedArray, CastTraitsSmi, ()>);
rt::forward!(TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>> as handles::Is<Union<Smi, Weak<FixedArray>>, ReadOnly<FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_read_only_2::<FixedArray, Smi, FixedArray, CastTraitsSmi, ()>);

impl<T: Copy> handles::Is<Union<FixedArray, Weak<T>>, ReadOnly<HeapObject>, (), (), (), (), (), (), false>
    for TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_heap_object_read_only_2::<FixedArray, T, CastTraitsFixedArray, ()>(value)
    }
}

rt::forward!(TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject> as handles::Is<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, ReadOnly<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_heap_object_read_only_2::<ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject> as handles::Is<Union<Smi, Weak<FixedArray>>, ReadOnly<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_heap_object_read_only_2::<Smi, FixedArray, CastTraitsSmi, ()>);

impl<T: Copy> handles::Is<Union<FixedArray, Weak<T>>, Smi, (), (), (), (), (), (), false> for TaggedSmi {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_smi_2::<FixedArray, T, CastTraitsFixedArray, ()>(value) }
}

rt::forward!(TaggedSmi as handles::Is<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, Smi, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_smi_2::<ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(TaggedSmi as handles::Is<Union<Smi, Weak<FixedArray>>, Smi, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_smi_2::<Smi, FixedArray, CastTraitsSmi, ()>);

impl<T: Copy> handles::Is<Union<FixedArray, Weak<T>>, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<FixedArray, ByteArray>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_3::<FixedArray, ByteArray, TaggedHeapObject, FixedArray, T, CastTraitsFixedArray, ()>(
            value,
        )
    }
}

impl<T: Copy>
    handles::Is<Union<FixedArray, Weak<T>>, Union<ReadOnly<FixedArray>, ByteArray>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<ReadOnly<FixedArray>, ByteArray>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_3::<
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

impl<T: Copy> handles::Is<Union<FixedArray, Weak<T>>, Union<Smi, FixedArray>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<Smi, FixedArray>, TaggedObject>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_3::<Smi, FixedArray, TaggedObject, FixedArray, T, CastTraitsFixedArray, ()>(value)
    }
}

rt::forward!(TaggedUnion<Union<FixedArray, ByteArray>> as handles::Is<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_3::<FixedArray, ByteArray, TaggedHeapObject, ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(TaggedUnion<Union<ReadOnly<FixedArray>, ByteArray>> as handles::Is<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, Union<ReadOnly<FixedArray>, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_3::<ReadOnly<FixedArray>, ByteArray, TaggedHeapObject, ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(TaggedUnion<Union<Smi, FixedArray>, TaggedObject> as handles::Is<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, Union<Smi, FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_3::<Smi, FixedArray, TaggedObject, ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(TaggedUnion<Union<FixedArray, ByteArray>> as handles::Is<Union<Smi, Weak<FixedArray>>, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_3::<FixedArray, ByteArray, TaggedHeapObject, Smi, FixedArray, CastTraitsSmi, ()>);
rt::forward!(TaggedUnion<Union<ReadOnly<FixedArray>, ByteArray>> as handles::Is<Union<Smi, Weak<FixedArray>>, Union<ReadOnly<FixedArray>, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_3::<ReadOnly<FixedArray>, ByteArray, TaggedHeapObject, Smi, FixedArray, CastTraitsSmi, ()>);
rt::forward!(TaggedUnion<Union<Smi, FixedArray>, TaggedObject> as handles::Is<Union<Smi, Weak<FixedArray>>, Union<Smi, FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_3::<Smi, FixedArray, TaggedObject, Smi, FixedArray, CastTraitsSmi, ()>);

impl<T: Copy, U: Copy>
    handles::Is<Union<FixedArray, Weak<T>>, Union<FixedArray, Weak<ByteArray>>, U, (), (), (), (), (), false>
    for TaggedUnionByteArrayWeakUnion
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_5::<FixedArray, Weak<ByteArray>, FixedArray, T, CastTraitsFixedArray, (), FixedArray, U>(
            value,
        )
    }
}

impl<T: Copy, U: Copy>
    handles::Is<Union<FixedArray, Weak<T>>, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, U, (), (), (), (), (), false>
    for TaggedUnionByteArrayWeakReadOnly
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_5::<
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

impl<T: Copy, U: Copy>
    handles::Is<Union<FixedArray, Weak<T>>, Union<Weak<FixedArray>, ByteArray>, U, (), (), (), (), (), false>
    for TaggedUnionByteArray
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_5::<Weak<FixedArray>, ByteArray, FixedArray, T, CastTraitsFixedArray, (), FixedArray, U>(
            value,
        )
    }
}

rt::forward!(TaggedUnionByteArrayWeakUnion as handles::Is<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, Union<FixedArray, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_5::<FixedArray, Weak<ByteArray>, ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, FixedArray, CastTraitsByteArray>);
rt::forward!(TaggedUnionByteArrayWeakReadOnly as handles::Is<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_5::<ReadOnly<FixedArray>, Weak<ByteArray>, ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, ReadOnly<FixedArray>, CastTraitsByteArray>);
rt::forward!(TaggedUnionByteArray as handles::Is<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, Union<Weak<FixedArray>, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_5::<Weak<FixedArray>, ByteArray, ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, FixedArray, CastTraitsByteArray>);

impl<T: Copy, U: Copy>
    handles::Is<Union<FixedArray, Weak<T>>, Union<FixedArray, Weak<FixedArray>>, U, (), (), (), (), (), false>
    for TaggedUnionFixedArrayWeakFixedArray
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_fixed_array_union_2::<FixedArray, T, CastTraitsFixedArray, (), U>(value)
    }
}

rt::forward!(TaggedUnionFixedArrayWeakFixedArray as handles::Is<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, Union<FixedArray, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_fixed_array_union_2::<ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, CastTraitsByteArray>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> handles::Is<Union<FixedArray, Weak<T>>, HeapObjectReference, U, (), (), (), (), (), false>
    for TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_tagged_2::<HeapObjectReference, FixedArray, T, CastTraitsFixedArray, TaggedHeapObject, (), U>(
            value,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> handles::Is<Union<FixedArray, Weak<T>>, MaybeObject, U, (), (), (), (), (), false>
    for TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_tagged_2::<MaybeObject, FixedArray, T, CastTraitsFixedArray, TaggedObject, (), U>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, HeapObjectReference, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_tagged_2::<HeapObjectReference, ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedHeapObject, CastTraitsFixedArray, CastTraitsByteArray>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, MaybeObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_tagged_2::<MaybeObject, ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedObject, CastTraitsFixedArray, CastTraitsByteArray>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    handles::Is<Union<FixedArray, Weak<T>>, Union<Smi, Weak<FixedArray>>, U, (), (), (), (), (), false>
    for TaggedUnionFixedArrayWeakSmi
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_smi_union::<FixedArray, T, CastTraitsFixedArray, (), U>(value) }
}

#[cfg(feature = "unittests")]
rt::forward!(TaggedUnionFixedArrayWeakSmi as handles::Is<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, Union<Smi, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_smi_union::<ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, CastTraitsByteArray>);

impl<T: Copy, U: Copy>
    handles::Is<Union<FixedArray, Weak<T>>, Union<Weak<FixedArray>, Weak<ByteArray>>, U, (), (), (), (), (), false>
    for TaggedUnionByteArrayWeakWeak
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_fixed_array_weak::<FixedArray, T, CastTraitsFixedArray, (), U>(value) }
}

rt::forward!(TaggedUnionByteArrayWeakWeak as handles::Is<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, Union<Weak<FixedArray>, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_fixed_array_weak::<ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, CastTraitsByteArray>);

impl<T: Copy, U: Copy, V: Copy> handles::Is<Union<FixedArray, Weak<T>>, Weak<U>, V, (), (), (), (), (), false>
    for TaggedWeak<Weak<U>>
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_weak_2::<U, FixedArray, T, CastTraitsFixedArray, (), V>(value) }
}

impl<T: Copy> handles::Is<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, Weak<T>, (), (), (), (), (), (), false>
    for TaggedWeak<Weak<T>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_weak_2::<
            T,
            ReadOnly<FixedArray>,
            ByteArray,
            CastTraitsReadOnly<ReadOnly<FixedArray>>,
            CastTraitsFixedArray,
            CastTraitsByteArray,
        >(value)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> handles::Is<Union<FixedArray, Weak<T>>, Weak<HeapObject>, U, (), (), (), (), (), false>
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
rt::forward!(TaggedHeapObjectWeak as handles::Is<Union<ReadOnly<FixedArray>, Weak<ByteArray>>, Weak<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_heap_object_weak_2::<ReadOnly<FixedArray>, ByteArray, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray, CastTraitsByteArray>);
rt::forward!(TaggedUnionByteArrayWeakUnion as handles::Is<Union<Smi, FixedArray>, Union<FixedArray, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_2::<FixedArray, Weak<ByteArray>, FixedArray, CastTraitsFixedArray, TaggedHeapObject, (), FixedArray, ByteArray>);
rt::forward!(TaggedUnionByteArrayWeakReadOnly as handles::Is<Union<Smi, FixedArray>, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_2::<ReadOnly<FixedArray>, Weak<ByteArray>, FixedArray, CastTraitsFixedArray, TaggedHeapObject, (), ReadOnly<FixedArray>, ByteArray>);
rt::forward!(TaggedUnionFixedArrayWeakSmi as handles::Is<Union<Smi, FixedArray>, Union<Smi, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_2::<Smi, Weak<FixedArray>, FixedArray, CastTraitsFixedArray, TaggedObject, (), Smi, FixedArray>);

impl<T: Copy> handles::Is<Union<Smi, FixedArray>, Union<Weak<FixedArray>, T>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_2::<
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

rt::forward!(TaggedUnionByteArrayWeakUnion as handles::Is<Number, Union<FixedArray, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_2::<FixedArray, Weak<ByteArray>, HeapNumber, CastTraitsHeapNumber, TaggedHeapObject, (), FixedArray, ByteArray>);
rt::forward!(TaggedUnionByteArrayWeakReadOnly as handles::Is<Number, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_2::<ReadOnly<FixedArray>, Weak<ByteArray>, HeapNumber, CastTraitsHeapNumber, TaggedHeapObject, (), ReadOnly<FixedArray>, ByteArray>);
rt::forward!(TaggedUnionFixedArrayWeakSmi as handles::Is<Number, Union<Smi, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_2::<Smi, Weak<FixedArray>, HeapNumber, CastTraitsHeapNumber, TaggedObject, (), Smi, FixedArray>);

impl<T: Copy> handles::Is<Number, Union<Weak<FixedArray>, T>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_2::<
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

rt::forward!(TaggedUnionByteArrayWeakUnion as handles::Is<Union<Smi, ReadOnly<FixedArray>>, Union<FixedArray, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_2::<FixedArray, Weak<ByteArray>, ReadOnly<FixedArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedHeapObject, CastTraitsFixedArray, FixedArray, ByteArray>);
rt::forward!(TaggedUnionByteArrayWeakReadOnly as handles::Is<Union<Smi, ReadOnly<FixedArray>>, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_2::<ReadOnly<FixedArray>, Weak<ByteArray>, ReadOnly<FixedArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedHeapObject, CastTraitsFixedArray, ReadOnly<FixedArray>, ByteArray>);
rt::forward!(TaggedUnionFixedArrayWeakSmi as handles::Is<Union<Smi, ReadOnly<FixedArray>>, Union<Smi, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_union_2::<Smi, Weak<FixedArray>, ReadOnly<FixedArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedObject, CastTraitsFixedArray, Smi, FixedArray>);

impl<T: Copy> handles::Is<Union<Smi, ReadOnly<FixedArray>>, Union<Weak<FixedArray>, T>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<Weak<FixedArray>, T>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_union_union_2::<
            Weak<FixedArray>,
            T,
            ReadOnly<FixedArray>,
            CastTraitsReadOnly<ReadOnly<FixedArray>>,
            TaggedHeapObject,
            CastTraitsFixedArray,
            FixedArray,
            ByteArray,
        >(value)
    }
}

rt::forward!(TaggedUnionFixedArrayWeakFixedArray as handles::Is<Union<Smi, FixedArray>, Union<FixedArray, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_fixed_array_union::<FixedArray, CastTraitsFixedArray, ()>);
rt::forward!(TaggedUnionFixedArrayWeakFixedArray as handles::Is<Number, Union<FixedArray, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_fixed_array_union::<HeapNumber, CastTraitsHeapNumber, ()>);
rt::forward!(TaggedUnionFixedArrayWeakFixedArray as handles::Is<Union<Smi, ReadOnly<FixedArray>>, Union<FixedArray, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_fixed_array_union::<ReadOnly<FixedArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<Union<Smi, FixedArray>, HeapObjectReference, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_tagged::<HeapObjectReference, FixedArray, CastTraitsFixedArray, TaggedHeapObject, ()>);
rt::forward!(TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<Union<Smi, FixedArray>, MaybeObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_tagged::<MaybeObject, FixedArray, CastTraitsFixedArray, TaggedObject, ()>);
rt::forward!(TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<Number, HeapObjectReference, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_tagged::<HeapObjectReference, HeapNumber, CastTraitsHeapNumber, TaggedHeapObject, ()>);
rt::forward!(TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<Number, MaybeObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_tagged::<MaybeObject, HeapNumber, CastTraitsHeapNumber, TaggedObject, ()>);
rt::forward!(TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<Union<Smi, ReadOnly<FixedArray>>, HeapObjectReference, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_tagged::<HeapObjectReference, ReadOnly<FixedArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedHeapObject, CastTraitsFixedArray>);
rt::forward!(TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<Union<Smi, ReadOnly<FixedArray>>, MaybeObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_union_tagged::<MaybeObject, ReadOnly<FixedArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, TaggedObject, CastTraitsFixedArray>);

impl<T: Copy> handles::Is<Union<Smi, FixedArray>, Weak<T>, (), (), (), (), (), (), false> for TaggedWeak<Weak<T>> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_weak::<T, FixedArray, CastTraitsFixedArray, ()>(value) }
}

impl<T: Copy> handles::Is<Number, Weak<T>, (), (), (), (), (), (), false> for TaggedWeak<Weak<T>> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_union_weak::<T, HeapNumber, CastTraitsHeapNumber, ()>(value) }
}

impl<T: Copy> handles::Is<Union<Smi, ReadOnly<FixedArray>>, Weak<T>, (), (), (), (), (), (), false>
    for TaggedWeak<Weak<T>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool {
        is_union_weak::<T, ReadOnly<FixedArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>(value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TaggedHeapObjectWeak as handles::Is<Union<Smi, FixedArray>, Weak<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_heap_object_weak::<FixedArray, CastTraitsFixedArray, ()>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedHeapObjectWeak as handles::Is<Number, Weak<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_heap_object_weak::<HeapNumber, CastTraitsHeapNumber, ()>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedHeapObjectWeak as handles::Is<Union<Smi, ReadOnly<FixedArray>>, Weak<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_union_heap_object_weak::<ReadOnly<FixedArray>, CastTraitsReadOnly<ReadOnly<FixedArray>>, CastTraitsFixedArray>);
rt::forward!(TaggedHeapObject as handles::Is<JSAny, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_js_any::<HeapObject, TaggedHeapObject>);
rt::forward!(TaggedObject as handles::Is<JSAny, Object, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_js_any::<Object, TaggedObject>);

impl<T: Copy> handles::Is<JSAny, Union<T, ByteArray>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<T, ByteArray>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_js_any_union_union::<T, ByteArray, TaggedHeapObject>(value) }
}

rt::forward!(TaggedUnion<Union<Smi, FixedArray>, TaggedObject> as handles::Is<JSAny, Union<Smi, FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_js_any_union_union::<Smi, FixedArray, TaggedObject>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnionFixedArrayWeakFixedArray as handles::Is<JSAny, Union<FixedArray, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_js_any);
rt::forward!(TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<JSAny, HeapObjectReference, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_js_any_union_tagged::<HeapObjectReference, TaggedHeapObject>);
rt::forward!(TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<JSAny, MaybeObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_js_any_union_tagged::<MaybeObject, TaggedObject>);
rt::forward!(TaggedHeapObject as handles::Is<JSPrimitive, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_js_primitive::<HeapObject, TaggedHeapObject>);
rt::forward!(TaggedObject as handles::Is<JSPrimitive, Object, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_js_primitive::<Object, TaggedObject>);

impl<T: Copy> handles::Is<JSPrimitive, Union<T, ByteArray>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<T, ByteArray>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_js_primitive_union_union::<T, ByteArray, TaggedHeapObject>(value) }
}

rt::forward!(TaggedUnion<Union<Smi, FixedArray>, TaggedObject> as handles::Is<JSPrimitive, Union<Smi, FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_js_primitive_union_union::<Smi, FixedArray, TaggedObject>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnionFixedArrayWeakFixedArray as handles::Is<JSPrimitive, Union<FixedArray, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_js_primitive);
rt::forward!(TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<JSPrimitive, HeapObjectReference, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_js_primitive_union_tagged::<HeapObjectReference, TaggedHeapObject>);
rt::forward!(TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<JSPrimitive, MaybeObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_js_primitive_union_tagged::<MaybeObject, TaggedObject>);
rt::forward!(TaggedHeapObject as handles::Is<MaybeObject, HeapObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_maybe_object::<HeapObject, TaggedHeapObject>);
rt::forward!(TaggedObject as handles::Is<MaybeObject, Object, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_maybe_object::<Object, TaggedObject>);

impl<T: Copy> handles::Is<MaybeObject, Union<T, ByteArray>, (), (), (), (), (), (), false>
    for TaggedUnion<Union<T, ByteArray>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_maybe_object_union_union::<T, ByteArray, TaggedHeapObject>(value) }
}

rt::forward!(TaggedUnion<Union<Smi, FixedArray>, TaggedObject> as handles::Is<MaybeObject, Union<Smi, FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_maybe_object_union_union::<Smi, FixedArray, TaggedObject>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnionFixedArrayWeakFixedArray as handles::Is<MaybeObject, Union<FixedArray, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_maybe_object);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<MaybeObject, HeapObjectReference, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_maybe_object_union_tagged::<HeapObjectReference, TaggedHeapObject>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<MaybeObject, MaybeObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_maybe_object_union_tagged::<MaybeObject, TaggedObject>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnionFixedArrayWeakSmi as handles::Is<MaybeObject, Union<Smi, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_smi_union_maybe_object);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnionByteArrayWeakWeak as handles::Is<MaybeObject, Union<Weak<FixedArray>, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_weak_maybe_object);
rt::forward!(TaggedUnionByteArrayWeakUnion as handles::Is<Union<Smi, Weak<FixedArray>>, Union<FixedArray, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_smi_union_union::<FixedArray, Weak<ByteArray>>);
rt::forward!(TaggedUnionByteArrayWeakReadOnly as handles::Is<Union<Smi, Weak<FixedArray>>, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_smi_union_union::<ReadOnly<FixedArray>, Weak<ByteArray>>);
rt::forward!(TaggedUnionByteArray as handles::Is<Union<Smi, Weak<FixedArray>>, Union<Weak<FixedArray>, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_smi_union_union::<Weak<FixedArray>, ByteArray>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnionFixedArrayWeakFixedArray as handles::Is<Union<Smi, Weak<FixedArray>>, Union<FixedArray, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_smi);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<Union<Smi, Weak<FixedArray>>, HeapObjectReference, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_smi_union_tagged::<HeapObjectReference>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<Union<Smi, Weak<FixedArray>>, MaybeObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_smi_union_tagged::<MaybeObject>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnionFixedArrayWeakSmi as handles::Is<Union<Smi, Weak<FixedArray>>, Union<Smi, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_smi_union_tagged::<Union<Smi, Weak<FixedArray>>>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnionByteArrayWeakWeak as handles::Is<Union<Smi, Weak<FixedArray>>, Union<Weak<FixedArray>, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_weak_smi);

impl<T: Copy> handles::Is<Union<Smi, Weak<FixedArray>>, Weak<T>, (), (), (), (), (), (), false>
    for TaggedWeak<Weak<T>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_smi_union_weak::<T>(value) }
}

#[cfg(feature = "unittests")]
rt::forward!(TaggedHeapObjectWeak as handles::Is<Union<Smi, Weak<FixedArray>>, Weak<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_heap_object_weak_smi_union);

impl<U: Copy> handles::Is<Union<Weak<FixedArray>, ByteArray>, U, (), (), (), (), (), (), false> for Tagged<U> {
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_2::<U>(value) }
}

#[cfg(feature = "unittests")]
rt::forward!(TaggedClearedWeakValue as handles::Is<Union<Weak<FixedArray>, ByteArray>, ClearedWeakValue, (), (), (), (), (), (), false>: is(value: Self) -> bool = casting::is_cleared_weak_value);
rt::forward!(TaggedReadOnly<ReadOnly<ByteArray>, Tagged<ByteArray>> as handles::Is<Union<Weak<FixedArray>, ByteArray>, ReadOnly<ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_read_only::<ByteArray>);
rt::forward!(TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>> as handles::Is<Union<Weak<FixedArray>, ByteArray>, ReadOnly<FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_read_only::<FixedArray>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject> as handles::Is<Union<Weak<FixedArray>, ByteArray>, ReadOnly<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_heap_object_read_only_fixed_array);
#[cfg(feature = "unittests")]
rt::forward!(TaggedSmi as handles::Is<Union<Weak<FixedArray>, ByteArray>, Smi, (), (), (), (), (), (), false>: is(value: Self) -> bool = casting::is_smi);
rt::forward!(TaggedUnion<Union<FixedArray, ByteArray>> as handles::Is<Union<Weak<FixedArray>, ByteArray>, Union<FixedArray, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_union::<FixedArray, ByteArray, TaggedHeapObject>);
rt::forward!(TaggedUnion<Union<ReadOnly<FixedArray>, ByteArray>> as handles::Is<Union<Weak<FixedArray>, ByteArray>, Union<ReadOnly<FixedArray>, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_union::<ReadOnly<FixedArray>, ByteArray, TaggedHeapObject>);
rt::forward!(TaggedUnion<Union<Smi, FixedArray>, TaggedObject> as handles::Is<Union<Weak<FixedArray>, ByteArray>, Union<Smi, FixedArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_union::<Smi, FixedArray, TaggedObject>);
rt::forward!(TaggedUnionByteArrayWeakUnion as handles::Is<Union<Weak<FixedArray>, ByteArray>, Union<FixedArray, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_union_2::<FixedArray, Weak<ByteArray>, FixedArray>);
rt::forward!(TaggedUnionByteArrayWeakReadOnly as handles::Is<Union<Weak<FixedArray>, ByteArray>, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_union_2::<ReadOnly<FixedArray>, Weak<ByteArray>, ReadOnly<FixedArray>>);
rt::forward!(TaggedUnionByteArray as handles::Is<Union<Weak<FixedArray>, ByteArray>, Union<Weak<FixedArray>, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_union_2::<Weak<FixedArray>, ByteArray, FixedArray>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnionFixedArrayWeakFixedArray as handles::Is<Union<Weak<FixedArray>, ByteArray>, Union<FixedArray, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_fixed_array);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<Union<Weak<FixedArray>, ByteArray>, HeapObjectReference, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_tagged_2::<HeapObjectReference, TaggedHeapObject>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<Union<Weak<FixedArray>, ByteArray>, MaybeObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_tagged_2::<MaybeObject, TaggedObject>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnionFixedArrayWeakSmi as handles::Is<Union<Weak<FixedArray>, ByteArray>, Union<Smi, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_smi_union_fixed_array);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnionByteArrayWeakWeak as handles::Is<Union<Weak<FixedArray>, ByteArray>, Union<Weak<FixedArray>, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_weak_fixed_array);

impl<T: Copy> handles::Is<Union<Weak<FixedArray>, ByteArray>, Weak<T>, (), (), (), (), (), (), false>
    for TaggedWeak<Weak<T>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_weak::<T>(value) }
}

#[cfg(feature = "unittests")]
rt::forward!(TaggedHeapObjectWeak as handles::Is<Union<Weak<FixedArray>, ByteArray>, Weak<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_heap_object_weak_fixed_array);
rt::forward!(TaggedUnionByteArrayWeakUnion as handles::Is<Union<Weak<FixedArray>, Weak<ByteArray>>, Union<FixedArray, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_union_3::<FixedArray, Weak<ByteArray>>);
rt::forward!(TaggedUnionByteArrayWeakReadOnly as handles::Is<Union<Weak<FixedArray>, Weak<ByteArray>>, Union<ReadOnly<FixedArray>, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_union_3::<ReadOnly<FixedArray>, Weak<ByteArray>>);
rt::forward!(TaggedUnionByteArray as handles::Is<Union<Weak<FixedArray>, Weak<ByteArray>>, Union<Weak<FixedArray>, ByteArray>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_union_3::<Weak<FixedArray>, ByteArray>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnionFixedArrayWeakFixedArray as handles::Is<Union<Weak<FixedArray>, Weak<ByteArray>>, Union<FixedArray, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_fixed_array_2);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<Union<Weak<FixedArray>, Weak<ByteArray>>, HeapObjectReference, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_tagged::<HeapObjectReference>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as handles::Is<Union<Weak<FixedArray>, Weak<ByteArray>>, MaybeObject, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_tagged::<MaybeObject>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnionFixedArrayWeakSmi as handles::Is<Union<Weak<FixedArray>, Weak<ByteArray>>, Union<Smi, Weak<FixedArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_union_tagged::<Union<Smi, Weak<FixedArray>>>);
#[cfg(feature = "unittests")]
rt::forward!(TaggedUnionByteArrayWeakWeak as handles::Is<Union<Weak<FixedArray>, Weak<ByteArray>>, Union<Weak<FixedArray>, Weak<ByteArray>>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_fixed_array_weak_fixed_array_2);

impl<T: Copy> handles::Is<Union<Weak<FixedArray>, Weak<ByteArray>>, Weak<T>, (), (), (), (), (), (), false>
    for TaggedWeak<Weak<T>>
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_fixed_array_weak_2::<T>(value) }
}

#[cfg(feature = "unittests")]
rt::forward!(TaggedHeapObjectWeak as handles::Is<Union<Weak<FixedArray>, Weak<ByteArray>>, Weak<HeapObject>, (), (), (), (), (), (), false>: is(value: Self) -> bool = is_heap_object_weak_fixed_array_2);

#[inline]
pub unsafe fn is_heap_object<T: Copy, U: Copy>(obj: *const HeapObject) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    is::<HeapObject, _, CastTraitsImpl<T>, U, (), false, (), U, (), _, _, _, _, _>(TaggedHeapObject::from_heap_object(
        obj,
    ))
}

pub trait AllowFromWithPage: Sized {
    unsafe fn allow_from(page: *const BasePage) -> bool;
}

/// C++ versions for `Is<T>` that accept pointers and references.
pub unsafe fn is_value<T: Copy>(value: *const BasePage) -> bool
where
    T: AllowFromWithPage,
{
    <T as AllowFromWithPage>::allow_from(value)
}

pub unsafe fn is_value_mutable_page<T: Copy>(value: *const MutablePage) -> bool
where
    T: AllowFromWithPage,
{
    <T as AllowFromWithPage>::allow_from(value as *const BasePage)
}

impl<T: Copy, T_2: Copy> Is<T, BasePage, T_2> for *const BasePage
where
    T_2: AllowFromWithPage,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_value::<T_2>(value) }
}

impl<T: Copy, T_2: Copy> Is<T, MutablePage, T_2> for *const MutablePage
where
    T_2: AllowFromWithPage,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_value_mutable_page::<T_2>(value) }
}

pub trait Is<To, From, T>: Sized {
    unsafe fn is(value: Self) -> bool;
}

pub unsafe fn is_mut<To: Copy, From: Copy, T: Copy>(value: *mut From) -> bool
where
    *const From: Is<To, From, T>,
{
    <*const From as Is<To, From, T>>::is(value)
}

impl<To: Copy, From: Copy, T: Copy> Is<To, From, T> for *mut From
where
    *const From: Is<To, From, T>,
{
    #[inline(always)]
    unsafe fn is(value: Self) -> bool { is_mut::<To, From, T>(value) }
}

pub unsafe fn is_base_page<T: Copy>(value: *const BasePage) -> bool
where
    T: AllowFromWithPage,
{
    !value.is_null() && is_value::<T>(value)
}

pub unsafe fn is_base_page_mut<T: Copy>(value: *mut BasePage) -> bool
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
    <T as New<usize>>::new(value.base.ptr())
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
    <T as New<usize>>::new(value.base.ptr())
}

#[inline]
pub unsafe fn unchecked_cast_union<From: Copy, T: Copy>(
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

pub trait UncheckedCast<T, To, From>: Sized {
    unsafe fn unchecked_cast(value: Self) -> T;
}

/// `try_cast<T>(value, &out)` casts `value` to a tagged object of type `T` and
/// writes the value to `out`, returning true if the cast succeeded and false if
/// it failed.
#[inline]
pub unsafe fn try_cast_direct_handle<To: Copy, From: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    value: DirectHandle<From>,
    out: *mut DirectHandle<To>,
) -> bool
where
    T: handles::Is<To, From, U, V, (), W, X, (), false>,
    DirectHandle<From>: Deref<T>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_direct_handle::<To, _, T, U, V, W, X>(value) {
        return false;
    }
    *out = unchecked_cast_direct_handle(value);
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
    Y: Copy,
    Z: Copy,
    T2: Copy,
    const N: bool,
>(
    value: T,
    out: *mut U,
) -> bool
where
    T: handles::Is<To, From, V, W, X, Y, Z, T2, N> + UncheckedCast<U, To, From>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !<T as handles::Is<To, From, V, W, X, Y, Z, T2, N>>::is(value) {
        return false;
    }
    *out = <T as UncheckedCast<U, To, From>>::unchecked_cast(value);
    true
}

#[inline]
pub unsafe fn try_cast_handle<To: Copy, From: Copy, T: Copy>(value: Handle<From>, out: *mut Handle<To>) -> bool
where
    T: handles::Is<To, From, (), (), (), (), (), (), false>,
    Handle<From>: Deref<T>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !handles::is::<To, _, T>(value) {
        return false;
    }
    *out = handles::unchecked_cast(value);
    true
}

#[inline]
pub unsafe fn try_cast_tagged<To: Copy, From: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    value: Tagged<From, T>,
    out: *mut U,
) -> bool
where
    V: heap_layout::AllowFrom<T, W>,
    Tagged<From, T>: UncheckedCast<U, To, From>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_2::<To, _, _, V, W>(value) {
        return false;
    }
    *out = <Tagged<From, T> as UncheckedCast<U, To, From>>::unchecked_cast(value);
    true
}

#[inline]
pub unsafe fn try_cast_cleared_weak_value<To: Copy, T: Copy>(value: TaggedClearedWeakValue, out: *mut T) -> bool
where
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_cleared_weak_value::<To>(value) {
        return false;
    }
    *out = unchecked_cast_cleared_weak_value(value);
    true
}

#[inline]
pub unsafe fn try_cast_read_only<To: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
    out: *mut U,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    U: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_read_only::<To, _, V, W>(value) {
        return false;
    }
    *out = unchecked_cast_read_only(value);
    true
}

#[inline]
pub unsafe fn try_cast_heap_object_read_only<To: Copy, T: Copy, U: Copy, V: Copy>(
    value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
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
    *out = unchecked_cast_heap_object_read_only(value);
    true
}

#[inline]
pub unsafe fn try_cast_smi<To: Copy, T: Copy, U: Copy, V: Copy>(value: TaggedSmi, out: *mut T) -> bool
where
    U: heap_layout::AllowFrom<TaggedObject, V>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_smi::<To, U, V>(value) {
        return false;
    }
    *out = unchecked_cast_smi(value);
    true
}

#[inline]
pub unsafe fn try_cast_tagged_union<To: Copy, From: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedUnion<From, T>,
    out: *mut U,
) -> bool
where
    V: heap_layout::AllowFrom<T, W>,
    TaggedUnion<From, T>: UncheckedCast<U, To, From>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_union_tagged::<To, _, _, V, W>(value) {
        return false;
    }
    *out = <TaggedUnion<From, T> as UncheckedCast<U, To, From>>::unchecked_cast(value);
    true
}

#[inline]
pub unsafe fn try_cast_union<To: Copy, From: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    value: TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    out: *mut T,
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
    *out = unchecked_cast_union::<From, _>(value);
    true
}

#[inline]
pub unsafe fn try_cast_fixed_array_union<To: Copy, T: Copy, U: Copy, V: Copy>(
    value: TaggedUnionFixedArrayWeakFixedArray,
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
    *out = unchecked_cast_union::<Union<FixedArray, Weak<FixedArray>>, _>(value);
    true
}

#[inline]
pub unsafe fn try_cast_tagged_union_2<To: Copy, From: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedUnion<From, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    out: *mut T,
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
    *out = unchecked_cast_union::<From, _>(value);
    true
}

#[inline]
pub unsafe fn try_cast_weak<To: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedWeak<Weak<T>>,
    out: *mut U,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    U: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_weak::<To, _, V, W>(value) {
        return false;
    }
    *out = unchecked_cast_weak(value);
    true
}

#[inline]
pub unsafe fn try_cast_heap_object_weak<To: Copy, T: Copy, U: Copy, V: Copy>(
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
    *out = unchecked_cast_heap_object_weak(value);
    true
}

#[inline]
pub unsafe fn try_cast_direct_handle_union<To: Copy, From: Copy, T: Copy, U: Copy>(
    value: DirectHandle<From>,
    out: *mut DirectHandle<To>,
) -> bool
where
    U: heap_layout::AllowFrom<T, ()>,
    DirectHandle<From>: Deref<TaggedUnion<From, T>>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_direct_handle_union::<To, _, T, U>(value) {
        return false;
    }
    *out = unchecked_cast_direct_handle(value);
    true
}

#[inline]
pub unsafe fn try_cast_direct_handle_2<To: Copy, From: Copy, T: Copy>(
    value: DirectHandle<From>,
    out: *mut DirectHandle<To>,
) -> bool
where
    T: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_direct_handle_2::<To, _, T>(value) {
        return false;
    }
    *out = unchecked_cast_direct_handle(value);
    true
}

#[inline]
pub unsafe fn try_cast_js_any<To: Copy, T: Copy>(value: Handle<JSAny>, out: *mut Handle<To>) -> bool
where
    T: heap_layout::AllowFrom<TaggedObject, ()>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !handles::is_js_any::<To, T>(value) {
        return false;
    }
    *out = handles::unchecked_cast(value);
    true
}

#[inline]
pub unsafe fn try_cast_module_in_state<const N: i32>(
    value: Handle<InState<Module, N>>,
    out: *mut Handle<InState<SourceTextModule, N>>,
) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !handles::is_in_state::<InState<SourceTextModule, N>, _>(value) {
        return false;
    }
    *out = handles::unchecked_cast(value);
    true
}

#[inline]
pub unsafe fn try_cast_in_state<From: Copy>(
    value: DirectHandle<From>,
    out: *mut DirectHandle<
        InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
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
    *out = unchecked_cast_direct_handle(value);
    true
}

#[inline]
pub unsafe fn try_cast_tagged_object<From: Copy>(value: Tagged<From>, out: *mut TaggedObject) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_object(value) {
        return false;
    }
    *out = unchecked_cast_2(value);
    true
}

#[inline]
pub unsafe fn try_cast_read_only_object<T: Copy>(
    value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
    out: *mut TaggedObject,
) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_object_read_only(value) {
        return false;
    }
    *out = unchecked_cast_read_only(value);
    true
}

#[inline]
pub unsafe fn try_cast_union_object_2<T: Copy>(
    value: TaggedUnion<Union<T, ByteArray>>,
    out: *mut TaggedObject,
) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_object_union_2(value) {
        return false;
    }
    *out = unchecked_cast_union_3(value);
    true
}

#[inline]
pub unsafe fn try_cast_union_object<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    out: *mut TaggedObject,
) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_object_union::<T, U, V>(value) {
        return false;
    }
    *out = unchecked_cast_union::<Union<T, U>, _>(value);
    true
}

#[inline]
pub unsafe fn try_cast_weak_object<T: Copy>(value: TaggedWeak<Weak<T>>, out: *mut TaggedObject) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_object_weak(value) {
        return false;
    }
    *out = unchecked_cast_weak(value);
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
    *out = unchecked_cast_union::<From, _>(value);
    true
}

#[inline]
pub unsafe fn try_cast_weak_smi<T: Copy>(value: TaggedWeak<Weak<T>>, out: *mut TaggedSmi) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_smi_weak(value) {
        return false;
    }
    *out = unchecked_cast_weak(value);
    true
}

#[inline]
pub unsafe fn try_cast_module_handle(value: Handle<Module>, out: *mut Handle<SourceTextModule>) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !handles::is_2::<SourceTextModule, _, CastTraitsSourceTextModule>(value) {
        return false;
    }
    *out = handles::unchecked_cast(value);
    true
}

#[inline]
pub unsafe fn try_cast_union_weak<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    out: *mut V,
) -> bool
where
    X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    V: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_weak_union::<T, U, W, X>(value) {
        return false;
    }
    *out = unchecked_cast_union::<Union<T, U>, _>(value);
    true
}

#[inline]
pub unsafe fn try_cast_fixed_array_union_weak<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnionFixedArrayWeakFixedArray,
    out: *mut T,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_weak_fixed_array_union::<U, V>(value) {
        return false;
    }
    *out = unchecked_cast_union::<Union<FixedArray, Weak<FixedArray>>, _>(value);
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
    *out = unchecked_cast_union::<From, _>(value);
    true
}

#[inline]
pub unsafe fn try_cast_fixed_array_weak<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnionByteArrayWeakWeak,
    out: *mut T,
) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    T: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_weak_fixed_array_weak::<U, V>(value) {
        return false;
    }
    *out = unchecked_cast_union::<Union<Weak<FixedArray>, Weak<ByteArray>>, _>(value);
    true
}

#[inline]
pub unsafe fn try_cast_weak_weak<T: Copy, U: Copy, V: Copy, W: Copy>(value: TaggedWeak<Weak<T>>, out: *mut U) -> bool
where
    W: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    U: New<usize>,
{
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_weak_weak::<_, V, W>(value) {
        return false;
    }
    *out = unchecked_cast_weak(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn try_cast_heap_object_weak_weak<T: Copy, U: Copy, V: Copy>(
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
    *out = unchecked_cast_heap_object_weak(value);
    true
}

#[inline]
pub unsafe fn try_cast_ptr_const<Derived: Copy, T: Copy>(value: *const BasePage, out: *mut *const Derived) -> bool
where
    T: AllowFromWithPage,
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
    T: AllowFromWithPage,
{
    if !is_mut::<Derived, BasePage, T>(value) {
        return false;
    }
    *out = value as *const Derived;
    true
}

#[inline]
pub unsafe fn try_cast_ptr_2<Derived: Copy, T: Copy>(value: *mut BasePage, out: *mut *mut Derived) -> bool
where
    T: AllowFromWithPage,
{
    if !is_mut::<Derived, BasePage, T>(value) {
        return false;
    }
    *out = value as *mut Derived;
    true
}

#[inline]
pub unsafe fn try_cast_base_page_const_const<Derived: Copy, T: Copy>(
    value: *const BasePage,
    out: *mut *const Derived,
) -> bool
where
    T: AllowFromWithPage,
{
    if !is_base_page::<T>(value) {
        return false;
    }
    *out = value as *const Derived;
    true
}

#[inline]
pub unsafe fn try_cast_base_page_const<Derived: Copy, T: Copy>(value: *mut BasePage, out: *mut *const Derived) -> bool
where
    T: AllowFromWithPage,
{
    if !is_base_page_mut::<T>(value) {
        return false;
    }
    *out = value as *const Derived;
    true
}

#[inline]
pub unsafe fn try_cast_base_page<Derived: Copy, T: Copy>(value: *mut BasePage, out: *mut *mut Derived) -> bool
where
    T: AllowFromWithPage,
{
    if !is_base_page_mut::<T>(value) {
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
// DCHECK(GCAwareObjectTypeCheck<T>(object, heap));
pub unsafe fn gc_safe_cast<T: Copy>(object: TaggedObject, heap: *const Heap) -> Tagged<T> { unchecked_cast(object) }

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
    T_2: Copy,
    U: Copy,
    T: Copy,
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
    T: handles::Is<T_2, U, V, W, X, Y, Z, T2, N>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    <T as handles::Is<T_2, U, V, W, X, Y, Z, T2, N>>::is(value)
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
    is_fixed_array::<T, U, V>(value)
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
    is_object_read_only(value)
}

#[inline]
pub unsafe fn null_or_is_union_object_2<T: Copy>(value: TaggedUnion<Union<T, ByteArray>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_object_union_2(value)
}

#[inline]
pub unsafe fn null_or_is_union_object<T: Copy, U: Copy, V: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_object_union::<T, U, V>(value)
}

#[inline]
pub unsafe fn null_or_is_weak_object<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_object_weak(value)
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
    is_smi_weak(value)
}

#[inline]
pub unsafe fn null_or_is_union_weak_union<T: Copy, U: Copy, V: Copy, W: Copy>(
    value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool
where
    W: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_weak_union::<T, U, V, W>(value)
}

#[inline]
pub unsafe fn null_or_is_fixed_array_union_weak<T: Copy, U: Copy>(value: TaggedUnionFixedArrayWeakFixedArray) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_weak_fixed_array_union::<T, U>(value)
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
pub unsafe fn null_or_is_fixed_array_weak<T: Copy, U: Copy>(value: TaggedUnionByteArrayWeakWeak) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_weak_fixed_array_weak::<T, U>(value)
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
    is_weak_heap_object::<T, U>(value)
}

#[inline]
pub unsafe fn null_or_is_handle_2<T: Copy, U: Copy>(value: Handle<TrustedObject>) -> bool
where
    U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    value.base.is_null() || handles::is_2::<T, _, U>(value)
}

#[inline]
pub unsafe fn null_or_is_handle<T: Copy, U: Copy>(value: Handle<U>) -> bool
where
    CastTraitsInState<T>: AllowFromModule<U>,
{
    value.base.is_null() || handles::is_in_state::<T, _>(value)
}

#[inline]
pub unsafe fn null_or_is_direct_handle_code(value: DirectHandle<HeapObject>) -> bool {
    value.is_null() || is_direct_handle::<Code, _, TaggedHeapObject, _, _, _, _>(value)
}

#[inline]
pub unsafe fn null_or_is_direct_handle<T: Copy, U: Copy, V: Copy>(value: DirectHandle<U>) -> bool
where
    V: heap_layout::AllowFrom<TaggedHeapObject, ()>,
{
    value.is_null() || is_direct_handle_2::<T, _, V>(value)
}

pub unsafe fn null_or_is_value<Derived: Copy, T: Copy, U: Copy>(value: T) -> bool
where
    T: Is<Derived, BasePage, U>,
{
    <T as Is<Derived, BasePage, U>>::is(value)
}

pub unsafe fn null_or_is_ptr_const<T: Copy>(value: *const BasePage) -> bool
where
    T: AllowFromWithPage,
{
    value.is_null() || is_value::<T>(value)
}

pub unsafe fn null_or_is_ptr<Derived: Copy, Base: Copy, T: Copy>(value: *mut Base) -> bool
where
    *const Base: Is<Derived, Base, T>,
{
    value.is_null() || is_mut::<Derived, Base, T>(value)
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

/// `OutsideSandboxCast<T>(value)` casts `value` from an untrusted static type to
/// a tagged object of trusted type `T`, with a sandbox-only check that `value`
/// lives outside of the sandbox followed by a dynamic type check ensuring that
/// `value` is of type `T`. Null-valued holders are allowed.
#[inline]
pub unsafe fn outside_sandbox_cast_2<To: Copy, From: Copy, T: Copy, U: Copy>(
    value: Handle<From>,
    loc: SourceLocation,
) -> Handle<To>
where
    T: OutsideSandboxCast<To, U>,
    Handle<From>: Deref<T>,
{
    // Dereference the handle before SBXCHECK's DisallowSandboxAccess scope: if
    // `value` points to an in-sandbox object, `operator*`'s slow-DCHECK
    // validation reads its in-sandbox MemoryChunk header.
    if !value.base.is_null() {
        <T as OutsideSandboxCast<To, U>>::outside_sandbox_cast(<Handle<From> as Deref<T>>::deref(value));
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
    sbxcheck!(is::<HeapObject, _, CastTraitsImpl<To>, T, (), false, (), T, (), _, _, _, _, _>(value), c"Is<To>(value)");
    unchecked_cast_heap_object(value)
}

pub trait OutsideSandboxCast<To, T>: Sized {
    unsafe fn outside_sandbox_cast(value: Self) -> Tagged<To>;
}

impl<To: Copy, T: Copy> OutsideSandboxCast<To, T> for TaggedHeapObject
where
    T: heap_layout::AllowFrom<Self, ()>,
{
    #[inline(always)]
    unsafe fn outside_sandbox_cast(value: Self) -> Tagged<To> { outside_sandbox_cast::<To, T>(value) }
}

#[cfg(feature = "unittests")]
rt::forward!(TaggedObject as OutsideSandboxCast<TrustedByteArray, ()>: outside_sandbox_cast(value: Self) -> Tagged<TrustedByteArray> = outside_sandbox_cast_tagged);

#[inline]
pub unsafe fn sbx_cast_2<Derived: Copy, T: Copy>(from: *const BasePage) -> *const Derived
where
    T: AllowFromWithPage,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    sbxcheck!(null_or_is_value::<Derived, _, T>(from), c"NullOrIs<Derived>(from)");
    from as *const Derived
}

#[inline]
pub unsafe fn sbx_cast_const<Derived: Copy, T: Copy>(from: *mut BasePage) -> *const Derived
where
    T: AllowFromWithPage,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    sbxcheck!(null_or_is_value::<Derived, _, T>(from), c"NullOrIs<Derived>(from)");
    from as *const Derived
}

#[inline]
pub unsafe fn sbx_cast_3<Derived: Copy, T: Copy>(from: *mut BasePage) -> *mut Derived
where
    T: AllowFromWithPage,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    sbxcheck!(null_or_is_value::<Derived, _, T>(from), c"NullOrIs<Derived>(from)");
    from as *mut Derived
}

#[inline]
pub unsafe fn sbx_cast_ptr_const<Derived: Copy, T: Copy>(from: *const BasePage) -> *const Derived
where
    T: AllowFromWithPage,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    sbxcheck!(null_or_is_ptr_const::<T>(from), c"NullOrIs<Derived>(from)");
    from as *const Derived
}

#[inline]
pub unsafe fn sbx_cast_ptr_2<Derived: Copy, T: Copy>(from: *mut BasePage) -> *const Derived
where
    T: AllowFromWithPage,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    sbxcheck!(null_or_is_ptr::<Derived, BasePage, T>(from), c"NullOrIs<Derived>(from)");
    from as *const Derived
}

#[inline]
pub unsafe fn sbx_cast_ptr<Derived: Copy, Base: Copy, T: Copy>(from: *mut Base) -> *mut Derived
where
    *const Base: Is<Derived, Base, T>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    sbxcheck!(null_or_is_ptr::<Derived, Base, T>(from), c"NullOrIs<Derived>(from)");
    from as *mut Derived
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
    Y: Copy,
    Z: Copy,
    T2: Copy,
    const N: bool,
>(
    value: T,
) -> U
where
    T: handles::Is<To, From, V, W, X, Y, Z, T2, N> + UncheckedCast<U, To, From>,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<To>(value), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_2::<To, From, _, V, W, X, Y, Z, T2, N>(value), c"NullOrIs<To>(value)");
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
pub unsafe fn checked_cast_handle<To: Copy, From: Copy>(value: Handle<From>) -> Handle<To>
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
pub unsafe fn checked_cast_2<Derived: Copy, T: Copy>(from: *const BasePage) -> *const Derived
where
    T: AllowFromWithPage,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_value::<Derived, _, T>(from), c"NullOrIs<Derived>(from)");
    from as *const Derived
}

#[inline]
pub unsafe fn checked_cast_const<Derived: Copy, T: Copy>(from: *mut BasePage) -> *const Derived
where
    T: AllowFromWithPage,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_value::<Derived, _, T>(from), c"NullOrIs<Derived>(from)");
    from as *const Derived
}

#[inline]
pub unsafe fn checked_cast_3<Derived: Copy, T: Copy>(from: *mut BasePage) -> *mut Derived
where
    T: AllowFromWithPage,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_value::<Derived, _, T>(from), c"NullOrIs<Derived>(from)");
    from as *mut Derived
}

#[inline]
pub unsafe fn checked_cast_base_page<Derived: Copy, T: Copy>(from: *const BasePage) -> *const Derived
where
    T: AllowFromWithPage,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_ptr_const::<T>(from), c"NullOrIs<Derived>(from)");
    from as *const Derived
}

#[inline]
pub unsafe fn checked_cast_base_page_const<Derived: Copy, T: Copy>(from: *mut BasePage) -> *const Derived
where
    T: AllowFromWithPage,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_ptr::<Derived, BasePage, T>(from), c"NullOrIs<Derived>(from)");
    from as *const Derived
}

#[inline]
pub unsafe fn checked_cast_base_page_2<Derived: Copy, T: Copy>(from: *mut BasePage) -> *mut Derived
where
    T: AllowFromWithPage,
{
    // DCHECK_WITH_MSG_AND_LOC(null_or_is<Derived>(from), V8_PRETTY_FUNCTION_VALUE_OR("Cast type check"), loc);
    check!(null_or_is_ptr::<Derived, BasePage, T>(from), c"NullOrIs<Derived>(from)");
    from as *mut Derived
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
pub unsafe fn unchecked_cast_ptr<To: Copy, From: Copy, T: Copy>(value: *const From) -> Tagged<To>
where
    T: UncheckedCast<Tagged<To>, To, From> + NewAbstractCode<From>,
{
    <T as UncheckedCast<Tagged<To>, To, From>>::unchecked_cast(<T as NewAbstractCode<From>>::new(value))
}

pub trait NewAbstractCode<T>: Sized {
    unsafe fn new(ptr: *const T) -> Self;
}

#[inline]
pub unsafe fn trusted_cast_ptr<To: Copy, From: Copy, T: Copy, U: Copy>(value: *const From) -> T
where
    U: UncheckedCast<T, To, From> + NewAbstractCode<From>,
{
    trusted_cast::<To, From, _, _>(<U as NewAbstractCode<From>>::new(value))
}

#[inline]
pub unsafe fn cast_ptr<To: Copy, From: Copy, T: Copy>(value: *const From, loc: SourceLocation) -> Tagged<To>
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
        if value.base.is_cleared_weak() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        if !value.base.is_weak_weak() {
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
        if value.base.is_cleared_weak() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        if !value.base.is_weak_weak() {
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
        if value.base.is_cleared_weak() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        if !value.base.is_weak_weak() {
            return false;
        }
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which make_strong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        is::<HeapObject, _, CastTraitsImpl<T>, V, (), false, (), V, (), _, _, _, _, _>(tagged::make_strong(
            unchecked_cast_union::<U, _>(value),
        ))
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_weak<U: Copy>(value: TaggedUnionByteArrayWeakWeak) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        if value.base.is_cleared_weak() {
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
        if value.base.base.is_cleared_weak() {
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
        if value.base.is_cleared_weak() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which make_strong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        is::<HeapObject, _, CastTraitsImpl<T>, U, (), false, (), U, (), _, _, _, _, _>(tagged::make_strong(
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
        is::<U_2, _, W, X, Y, N, (), X, Y, N, (), (), (), ()>(value)
            || is::<U_2, _, Z, T2, T2_2, N, (), T2, T2_2, N, (), (), (), ()>(value)
    }

    #[inline]
    pub unsafe fn allow_from_union<U_2: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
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
    pub unsafe fn allow_from_fixed_array_union<U: Copy, V: Copy>(value: TaggedUnionFixedArrayWeakFixedArray) -> bool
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
    pub unsafe fn allow_from_heap_object_weak<U: Copy, V: Copy>(value: TaggedHeapObjectWeak) -> bool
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
            || is::<U_2, _, CastTraitsImplWeak<Weak<U>>, (), (), false, (), _, _, false, _, _, _, _>(value)
    }

    #[inline]
    pub unsafe fn allow_from_cleared_weak_value_2(value: TaggedClearedWeakValue) -> bool {
        is_cleared_weak_value::<T>(value)
            || is::<ClearedWeakValue, _, CastTraitsImplWeak<Weak<U>>, (), (), true, (), _, _, true, _, _, _, _>(value)
    }

    #[inline]
    pub unsafe fn allow_from_read_only_2<V: Copy, W: Copy, X: Copy>(
        value: TaggedReadOnly<ReadOnly<V>, Tagged<V>>,
    ) -> bool
    where
        W: heap_layout::AllowFrom<TaggedHeapObject, X>,
    {
        is_read_only::<T, _, W, X>(value)
            || is::<ReadOnly<V>, _, CastTraitsImplWeak<Weak<U>>, (), (), false, (), _, _, false, _, _, _, _>(value)
    }

    #[inline]
    pub unsafe fn allow_from_heap_object_read_only_2<V: Copy, W: Copy>(
        value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
    ) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    {
        is_heap_object_read_only::<T, V, W>(value)
            || is::<ReadOnly<HeapObject>, _, CastTraitsImplWeak<Weak<U>>, (), (), false, (), _, _, false, _, _, _, _>(
                value,
            )
    }

    #[inline]
    pub unsafe fn allow_from_smi_tagged_2<V: Copy, W: Copy>(value: TaggedSmi) -> bool
    where
        V: heap_layout::AllowFrom<TaggedObject, W>,
    {
        is_smi::<T, V, W>(value)
            || is::<Smi, _, CastTraitsImplWeak<Weak<U>>, (), (), false, (), _, _, false, _, _, _, _>(value)
    }

    #[inline]
    pub unsafe fn allow_from_union_3<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        value: TaggedUnion<Union<V, W>, X>,
    ) -> bool
    where
        Y: heap_layout::AllowFrom<X, Z>,
    {
        is_union_tagged::<T, _, _, Y, Z>(value)
            || is::<Union<V, W>, _, CastTraitsImplWeak<Weak<U>>, (), (), false, (), _, _, false, _, _, _, _>(value)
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
            || is_weak_union::<V, W, U, T2>(value)
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_union<V: Copy, W: Copy, X: Copy>(
        value: TaggedUnionFixedArrayWeakFixedArray,
    ) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
        X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        is_fixed_array::<T, V, W>(value) || is_weak_fixed_array_union::<U, X>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_tagged_union<U_2: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        value: TaggedUnion<U_2, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        V: heap_layout::AllowFrom<W, X>,
        W: New<usize>,
        Y: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        is_union_tagged_2::<T, U_2, V, W, X>(value) || is_weak_tagged::<U_2, U, Y>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_smi_union_tagged<V: Copy, W: Copy, X: Copy>(value: TaggedUnionFixedArrayWeakSmi) -> bool
    where
        V: heap_layout::AllowFrom<TaggedObject, W>,
        X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        is_union_union::<T, Union<Smi, Weak<FixedArray>>, V, TaggedObject, W, Smi, FixedArray>(value)
            || is_weak_tagged::<Union<Smi, Weak<FixedArray>>, U, X>(value)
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
        ) || is_weak_fixed_array_weak::<U, X>(value)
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
    pub unsafe fn allow_from_heap_object_weak<V: Copy, W: Copy, X: Copy>(value: TaggedHeapObjectWeak) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
        X: heap_layout::AllowFrom<TaggedHeapObject, ()>,
    {
        is_heap_object_weak::<T, V, W>(value) || is_weak_heap_object::<U, X>(value)
    }
}

impl<T: Copy> CastTraitsImplUnion<Union<Smi, T>> {
    #[inline]
    pub unsafe fn allow_from_union_2<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        value: TaggedUnion<Union<U, V>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        W: heap_layout::AllowFrom<X, Y>,
        TaggedUnion<Union<Z, T2>, X>: New<usize>,
    {
        is_smi_union::<Union<U, V>>(value) || is_union_union::<T, Union<U, V>, W, X, Y, Z, T2>(value)
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_union_2<U: Copy, V: Copy>(value: TaggedUnionFixedArrayWeakFixedArray) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    {
        is_smi_union::<Union<FixedArray, Weak<FixedArray>>>(value) || is_fixed_array::<T, U, V>(value)
    }

    #[inline]
    pub unsafe fn allow_from_tagged_union_2<U: Copy, V: Copy, W: Copy, X: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        V: heap_layout::AllowFrom<W, X>,
        W: New<usize>,
    {
        is_smi_union::<U>(value) || is_union_tagged_2::<T, U, V, W, X>(value)
    }

    #[inline]
    pub unsafe fn allow_from_weak<U: Copy, V: Copy, W: Copy>(value: TaggedWeak<Weak<U>>) -> bool
    where
        V: heap_layout::AllowFrom<TaggedHeapObject, W>,
    {
        is_smi_weak(value) || is_weak::<T, _, V, W>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_heap_object_weak_2<U: Copy, V: Copy>(value: TaggedHeapObjectWeak) -> bool
    where
        U: heap_layout::AllowFrom<TaggedHeapObject, V>,
    {
        is_heap_object_weak_smi(value) || is_heap_object_weak::<T, U, V>(value)
    }
}

impl CastTraitsImplUnion<JSAny> {
    #[inline]
    pub unsafe fn allow_from_tagged<U: Copy>(value: Tagged<U>) -> bool {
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
    pub unsafe fn allow_from_tagged_2<U: Copy, T: Copy>(value: T) -> bool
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
        is::<U, _, CastTraitsImpl<Smi>, CastTraitsSmi, (), false, (), CastTraitsSmi, (), _, _, _, _, _>(value)
            || (is::<
                U,
                _,
                CastTraitsImpl<HeapNumber>,
                CastTraitsHeapNumber,
                (),
                false,
                (),
                CastTraitsHeapNumber,
                (),
                _,
                _,
                _,
                _,
                _,
            >(value)
                || (is::<
                    U,
                    _,
                    CastTraitsImpl<BigInt>,
                    CastTraitsBigInt,
                    (),
                    false,
                    (),
                    CastTraitsBigInt,
                    (),
                    _,
                    _,
                    _,
                    _,
                    _,
                >(value)
                    || (is::<
                        U,
                        _,
                        CastTraitsImpl<String>,
                        CastTraitsString,
                        (),
                        false,
                        (),
                        CastTraitsString,
                        (),
                        _,
                        _,
                        _,
                        _,
                        _,
                    >(value)
                        || (is::<
                            U,
                            _,
                            CastTraitsImpl<Symbol>,
                            CastTraitsSymbol,
                            (),
                            false,
                            (),
                            CastTraitsSymbol,
                            (),
                            _,
                            _,
                            _,
                            _,
                            _,
                        >(value)
                            || (is::<
                                U,
                                _,
                                CastTraitsImpl<Boolean>,
                                CastTraitsBoolean,
                                (),
                                false,
                                (),
                                CastTraitsBoolean,
                                (),
                                _,
                                _,
                                _,
                                _,
                                _,
                            >(value)
                                || (is::<
                                    U,
                                    _,
                                    CastTraitsImpl<Null>,
                                    CastTraitsNull,
                                    (),
                                    false,
                                    (),
                                    CastTraitsNull,
                                    (),
                                    _,
                                    _,
                                    _,
                                    _,
                                    _,
                                >(value)
                                    || (is::<
                                        U,
                                        _,
                                        CastTraitsImpl<Undefined>,
                                        CastTraitsUndefined,
                                        (),
                                        false,
                                        (),
                                        CastTraitsUndefined,
                                        (),
                                        _,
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
                                            false,
                                            (),
                                            CastTraitsJSReceiver,
                                            (),
                                            _,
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
        is_smi_union::<Union<T, U>>(value)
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
        is_smi_union::<U>(value)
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
        is_smi_weak(value)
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
    pub unsafe fn allow_from_tagged<U: Copy>(value: Tagged<U>) -> bool {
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
    pub unsafe fn allow_from_tagged_2<U: Copy, T: Copy>(value: T) -> bool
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
        is::<U, _, CastTraitsImpl<Smi>, CastTraitsSmi, (), false, (), CastTraitsSmi, (), _, _, _, _, _>(value)
            || (is::<
                U,
                _,
                CastTraitsImpl<HeapNumber>,
                CastTraitsHeapNumber,
                (),
                false,
                (),
                CastTraitsHeapNumber,
                (),
                _,
                _,
                _,
                _,
                _,
            >(value)
                || (is::<
                    U,
                    _,
                    CastTraitsImpl<BigInt>,
                    CastTraitsBigInt,
                    (),
                    false,
                    (),
                    CastTraitsBigInt,
                    (),
                    _,
                    _,
                    _,
                    _,
                    _,
                >(value)
                    || (is::<
                        U,
                        _,
                        CastTraitsImpl<String>,
                        CastTraitsString,
                        (),
                        false,
                        (),
                        CastTraitsString,
                        (),
                        _,
                        _,
                        _,
                        _,
                        _,
                    >(value)
                        || (is::<
                            U,
                            _,
                            CastTraitsImpl<Symbol>,
                            CastTraitsSymbol,
                            (),
                            false,
                            (),
                            CastTraitsSymbol,
                            (),
                            _,
                            _,
                            _,
                            _,
                            _,
                        >(value)
                            || (is::<
                                U,
                                _,
                                CastTraitsImpl<Boolean>,
                                CastTraitsBoolean,
                                (),
                                false,
                                (),
                                CastTraitsBoolean,
                                (),
                                _,
                                _,
                                _,
                                _,
                                _,
                            >(value)
                                || (is::<
                                    U,
                                    _,
                                    CastTraitsImpl<Null>,
                                    CastTraitsNull,
                                    (),
                                    false,
                                    (),
                                    CastTraitsNull,
                                    (),
                                    _,
                                    _,
                                    _,
                                    _,
                                    _,
                                >(value)
                                    || is::<
                                        U,
                                        _,
                                        CastTraitsImpl<Undefined>,
                                        CastTraitsUndefined,
                                        (),
                                        false,
                                        (),
                                        CastTraitsUndefined,
                                        (),
                                        _,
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
        is_smi_union::<Union<T, U>>(value)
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
        is_smi_union::<U>(value)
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
        is_smi_weak(value)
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
    pub unsafe fn allow_from_tagged<U: Copy>(value: Tagged<U>) -> bool {
        is_2::<Smi, _, _, CastTraitsSmi, _>(value)
            || (is_2::<HeapObject, _, _, CastTraitsHeapObject, _>(value)
                || is::<U, _, CastTraitsImplWeak<Weak<HeapObject>>, (), (), false, (), _, _, false, _, _, _, _>(value))
    }

    #[inline]
    pub unsafe fn allow_from_tagged_2<U: Copy, T: Copy>(value: T) -> bool
    where
        CastTraitsSmi: heap_layout::AllowFrom<T, ()>,
        CastTraitsHeapObject: heap_layout::AllowFrom<T, ()>,
    {
        is::<U, _, CastTraitsImpl<Smi>, CastTraitsSmi, (), false, (), CastTraitsSmi, (), _, _, _, _, _>(value)
            || (is::<
                U,
                _,
                CastTraitsImpl<HeapObject>,
                CastTraitsHeapObject,
                (),
                false,
                (),
                CastTraitsHeapObject,
                (),
                _,
                _,
                _,
                _,
                _,
            >(value)
                || is::<U, _, CastTraitsImplWeak<Weak<HeapObject>>, (), (), false, (), _, _, false, _, _, _, _>(value))
    }

    #[inline]
    pub unsafe fn allow_from_read_only<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        is_read_only::<Smi, _, CastTraitsSmi, _>(value)
            || (is_read_only::<HeapObject, _, CastTraitsHeapObject, _>(value)
                || is::<ReadOnly<T>, _, CastTraitsImplWeak<Weak<HeapObject>>, (), (), false, (), _, _, false, _, _, _, _>(
                    value,
                ))
    }

    #[inline]
    pub unsafe fn allow_from<T: Copy, U: Copy, V: Copy>(value: TaggedUnion<Union<T, U>, V>) -> bool
    where
        CastTraitsSmi: heap_layout::AllowFrom<V, ()>,
        CastTraitsHeapObject: heap_layout::AllowFrom<V, ()>,
    {
        is_union_tagged::<Smi, _, _, CastTraitsSmi, ()>(value)
            || (is_union_tagged::<HeapObject, _, _, CastTraitsHeapObject, ()>(value)
                || is::<Union<T, U>, _, CastTraitsImplWeak<Weak<HeapObject>>, (), (), false, (), _, _, false, _, _, _, _>(
                    value,
                ))
    }

    #[inline]
    pub unsafe fn allow_from_union<T: Copy, U: Copy, V: Copy>(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        is_smi_union::<Union<T, U>>(value)
            || (is_union_union::<HeapObject, Union<T, U>, CastTraitsHeapObject, TaggedHeapObject, _, V, ByteArray>(
                value,
            ) || is_weak_union::<T, U, HeapObject, CastTraitsHeapObject>(value))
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
        is_smi_union::<U>(value)
            || (is_union_tagged_2::<HeapObject, U, CastTraitsHeapObject, T, ()>(value)
                || is_weak_tagged::<U, HeapObject, CastTraitsHeapObject>(value))
    }

    #[inline]
    pub unsafe fn allow_from_weak<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
        is_smi_weak(value)
            || (is_weak::<HeapObject, _, CastTraitsHeapObject, _>(value)
                || is_weak_weak::<_, HeapObject, CastTraitsHeapObject>(value))
    }
}

impl CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>> {
    #[inline]
    pub unsafe fn allow_from_union_5<T: Copy, U: Copy>(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        is_smi_union::<Union<T, U>>(value) || is_weak_union::<T, U, FixedArray, CastTraitsFixedArray>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_tagged_union_3<U: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        is_smi_union::<U>(value) || is_weak_tagged::<U, FixedArray, CastTraitsFixedArray>(value)
    }

    #[inline]
    pub unsafe fn allow_from_weak_3<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
        is_smi_weak(value) || is_weak_weak::<_, FixedArray, CastTraitsFixedArray>(value)
    }
}

impl CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>> {
    #[inline]
    pub unsafe fn allow_from_tagged_2<U: Copy>(value: Tagged<U>) -> bool {
        is::<U, _, CastTraitsImplWeak<Weak<FixedArray>>, (), (), false, (), _, _, false, _, _, _, _>(value)
            || is_2::<ByteArray, _, _, CastTraitsByteArray, _>(value)
    }

    #[inline]
    pub unsafe fn allow_from_read_only_2<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>) -> bool {
        is::<ReadOnly<T>, _, CastTraitsImplWeak<Weak<FixedArray>>, (), (), false, (), _, _, false, _, _, _, _>(value)
            || is_read_only::<ByteArray, _, CastTraitsByteArray, _>(value)
    }

    #[inline]
    pub unsafe fn allow_from_union_2<T: Copy, U: Copy, V: Copy>(value: TaggedUnion<Union<T, U>, V>) -> bool
    where
        CastTraitsByteArray: heap_layout::AllowFrom<V, ()>,
    {
        is::<Union<T, U>, _, CastTraitsImplWeak<Weak<FixedArray>>, (), (), false, (), _, _, false, _, _, _, _>(value)
            || is_union_tagged::<ByteArray, _, _, CastTraitsByteArray, ()>(value)
    }

    #[inline]
    pub unsafe fn allow_from_union_4<T: Copy, U: Copy, V: Copy>(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        is_weak_union::<T, U, FixedArray, CastTraitsFixedArray>(value)
            || is_union_union::<ByteArray, Union<T, U>, CastTraitsByteArray, TaggedHeapObject, _, V, ByteArray>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_tagged_union_2<U: Copy, T: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool
    where
        CastTraitsByteArray: heap_layout::AllowFrom<T, ()>,
        T: New<usize>,
    {
        is_weak_tagged::<U, FixedArray, CastTraitsFixedArray>(value)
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
    pub unsafe fn allow_from_union_2<T: Copy, U: Copy>(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        is_weak_union::<T, U, FixedArray, CastTraitsFixedArray>(value)
            || is_weak_union::<T, U, ByteArray, CastTraitsByteArray>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allow_from_tagged_union_2<U: Copy>(
        value: TaggedUnion<U, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        is_weak_tagged::<U, FixedArray, CastTraitsFixedArray>(value)
            || is_weak_tagged::<U, ByteArray, CastTraitsByteArray>(value)
    }

    #[inline]
    pub unsafe fn allow_from_weak<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool {
        is_weak_weak::<_, FixedArray, CastTraitsFixedArray>(value)
            || is_weak_weak::<_, ByteArray, CastTraitsByteArray>(value)
    }
}

rt::forward!(CastTraitsImplUnionBytecodeArray as AllowFrom<TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>, Union<Smi, TrustedObject>, (), (), false, (), (), (), ()>: allow_from(value: TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>) -> bool = Self::allow_from);

impl<V: Copy, U_2: Copy, T: Copy, U: Copy, W: Copy, X: Copy, Y: Copy, const N: bool, Z: Copy, T2: Copy, T2_2: Copy>
    AllowFrom<V, U_2, W, X, N, Y, Z, T2, T2_2> for CastTraitsImplUnion<Union<T, U>>
where
    W: AllowFrom<V, U_2, X, Y, N, (), (), (), ()>,
    Z: AllowFrom<V, U_2, T2, T2_2, N, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn allow_from(value: V) -> bool {
        CastTraitsImplUnion::<Union<T, U>>::allow_from::<U_2, V, W, X, Y, N, Z, T2, T2_2>(value)
    }
}

impl<U: Copy> AllowFrom<Tagged<U>, U, (), (), false, (), (), (), ()> for CastTraitsImplUnion<JSAny> {
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<U>) -> bool { CastTraitsImplUnion::<JSAny>::allow_from_tagged::<U>(value) }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<JSAny> as AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>: allow_from(value: TaggedClearedWeakValue) -> bool = Self::allow_from_js_any_cleared_weak_value);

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
    > for CastTraitsImplUnion<JSAny>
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
        CastTraitsImplUnion::<JSAny>::allow_from::<T, U, V, W, X>(value)
    }
}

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
    unsafe fn allow_from(value: Tagged<U>) -> bool { CastTraitsImplUnion::<JSPrimitive>::allow_from_tagged::<U>(value) }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<JSPrimitive> as AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>: allow_from(value: TaggedClearedWeakValue) -> bool = Self::allow_from_js_primitive_cleared_weak_value);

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
    > for CastTraitsImplUnion<JSPrimitive>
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
        CastTraitsImplUnion::<JSPrimitive>::allow_from::<T, U, V, W, X>(value)
    }
}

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
    unsafe fn allow_from(value: Tagged<U>) -> bool { CastTraitsImplUnion::<MaybeObject>::allow_from_tagged::<U>(value) }
}

#[cfg(feature = "unittests")]
rt::forward!(CastTraitsImplUnion<MaybeObject> as AllowFrom<TaggedClearedWeakValue, ClearedWeakValue, (), (), false, (), (), (), ()>: allow_from(value: TaggedClearedWeakValue) -> bool = Self::allow_from_maybe_object_cleared_weak_value);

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
    > for CastTraitsImplUnion<MaybeObject>
{
    #[inline(always)]
    unsafe fn allow_from(
        value: TaggedUnion<Union<T, U>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        CastTraitsImplUnion::<MaybeObject>::allow_from_union::<T, U, V>(value)
    }
}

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
        value.base.is_cleared_weak()
    }

    #[inline]
    pub unsafe fn allow_from_weak<T: Copy>(value: TaggedWeak<Weak<T>>) -> bool { value.base.base.is_cleared_weak() }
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
        value.base.is_heap_object_strong() && Self::allow_from_heap_object::<U>(unchecked_cast(value))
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
    pub unsafe fn allow_from(value: TaggedObject) -> bool { value.base.is_smi() }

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
    pub unsafe fn allow_from(value: TaggedObject) -> bool { value.base.is_heap_object_strong() }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { true }
}

rt::forward!(CastTraitsHeapObject as heap_layout::AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsHeapObject as heap_layout::AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);
