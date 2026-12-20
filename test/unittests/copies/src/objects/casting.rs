// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/casting.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::check;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, Handle, is, is_direct_handle, unchecked_cast_direct_handle};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle, MaybeHandle, unchecked_cast, unchecked_cast_maybe_direct_handle,
};
use crate::src::objects::casting;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    CastTraitsHeapObject, CastTraitsImpl, CastTraitsImplClearedWeakValue, CastTraitsImplUnion,
    CastTraitsImplUnionFixedArrayWeak, CastTraitsImplWeak, CastTraitsObject, CastTraitsSmi, is_fixed_array,
    is_heap_object_read_only, is_heap_object_weak, is_smi_union, is_union_union, is_weak_fixed_array_union,
    is_weak_fixed_array_weak, is_weak_heap_object, is_weak_tagged, outside_sandbox_cast, unchecked_cast_heap_object,
    unchecked_cast_heap_object_read_only, unchecked_cast_heap_object_weak, unchecked_cast_union,
};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::{ByteArray, TrustedByteArray};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    CastTraitsByteArray, CastTraitsFixedArray, CastTraitsHeapNumber, CastTraitsString, CastTraitsSymbol, HeapObject,
};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::{
    CastTraitsBigInt, CastTraitsBoolean, CastTraitsJSReceiver, CastTraitsTrustedByteArray, Object,
};
use crate::src::objects::oddball::{Boolean, CastTraitsNull, CastTraitsUndefined, Null, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{
    ClearedWeakValue, ReadOnly, Tagged, TaggedClearedWeakValue, TaggedHeapObject, TaggedHeapObjectWeak, TaggedObject,
    TaggedReadOnly, TaggedSmi, TaggedUnion, TaggedUnionByteArrayWeakWeak, TaggedUnionFixedArrayWeakFixedArray,
    TaggedUnionFixedArrayWeakSmi, Weak,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{HeapObjectReference, JSAny, JSPrimitive, MaybeObject, Union};
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::sandbox::outside_sandbox;

impl CastTraitsImpl<Object> {
    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool {
        CastTraitsObject::allow_from(TaggedObject::from_tagged_impl(value.base))
    }

    #[inline]
    pub unsafe fn allow_from_heap_object_read_only_object(
        value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
    ) -> bool {
        CastTraitsObject::allow_from(TaggedObject::from_tagged_impl(value.base.base))
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_object(value: TaggedUnionFixedArrayWeakFixedArray) -> bool {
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
            unchecked_cast_union::<Union<FixedArray, Weak<FixedArray>>, Tagged<FixedArray>>(value).base.base,
        ))
    }

    #[inline]
    pub unsafe fn allow_from_heap_object_reference(
        value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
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
            unchecked_cast_union::<HeapObjectReference, TaggedHeapObject>(value).base,
        ))
    }

    #[inline]
    pub unsafe fn allow_from_heap_object_weak_object(value: TaggedHeapObjectWeak) -> bool {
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
            unchecked_cast_heap_object_weak::<TaggedHeapObject>(value).base,
        ))
    }
}

impl CastTraitsImpl<Smi> {
    #[inline]
    pub unsafe fn allow_from_heap_object_weak_smi(value: TaggedHeapObjectWeak) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        // A weak-tagged word is never Smi-tagged, so no strength check needed.
        value.is_smi()
    }
}

/// `Is<T>(value)` checks membership in T, including reference strength.
#[inline]
pub unsafe fn is_heap_object(value: TaggedHeapObject) -> bool {
    CastTraitsImpl::<Object>::allow_from_heap_object(value)
}

#[inline]
pub unsafe fn is_heap_object_read_only_object(value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>) -> bool {
    CastTraitsImpl::<Object>::allow_from_heap_object_read_only_object(value)
}

#[inline]
pub unsafe fn is_fixed_array_union_object(value: TaggedUnionFixedArrayWeakFixedArray) -> bool {
    CastTraitsImpl::<Object>::allow_from_fixed_array_object(value)
}

#[inline]
pub unsafe fn is_heap_object_reference(
    value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    CastTraitsImpl::<Object>::allow_from_heap_object_reference(value)
}

#[inline]
pub unsafe fn is_heap_object_weak_object(value: TaggedHeapObjectWeak) -> bool {
    CastTraitsImpl::<Object>::allow_from_heap_object_weak_object(value)
}

#[inline]
pub unsafe fn is_heap_object_weak_smi(value: TaggedHeapObjectWeak) -> bool {
    CastTraitsImpl::<Smi>::allow_from_heap_object_weak_smi(value)
}

#[inline]
pub unsafe fn is_fixed_array_union_js_any(value: TaggedUnionFixedArrayWeakFixedArray) -> bool {
    CastTraitsImplUnion::<JSAny>::allow_from_js_any_fixed_array(value)
}

#[inline]
pub unsafe fn is_fixed_array_union_js_primitive(value: TaggedUnionFixedArrayWeakFixedArray) -> bool {
    CastTraitsImplUnion::<JSPrimitive>::allow_from_js_primitive_fixed_array(value)
}

#[inline]
pub unsafe fn is_fixed_array_union_maybe_object(value: TaggedUnionFixedArrayWeakFixedArray) -> bool {
    CastTraitsImplUnion::<MaybeObject>::allow_from_maybe_object_fixed_array_union(value)
}

#[inline]
pub unsafe fn is_smi_union_maybe_object(value: TaggedUnionFixedArrayWeakSmi) -> bool {
    CastTraitsImplUnion::<MaybeObject>::allow_from_maybe_object_smi_union(value)
}

#[inline]
pub unsafe fn is_fixed_array_weak_maybe_object(value: TaggedUnionByteArrayWeakWeak) -> bool {
    CastTraitsImplUnion::<MaybeObject>::allow_from_maybe_object_fixed_array_weak(value)
}

#[inline]
pub unsafe fn is_fixed_array_union_smi(value: TaggedUnionFixedArrayWeakFixedArray) -> bool {
    CastTraitsImplUnion::<Union<Smi, Weak<FixedArray>>>::allow_from_smi_union_fixed_array_union(value)
}

#[inline]
pub unsafe fn is_fixed_array_weak_smi(value: TaggedUnionByteArrayWeakWeak) -> bool {
    CastTraitsImplUnion::<Union<Smi, Weak<FixedArray>>>::allow_from_smi_union_fixed_array_weak(value)
}

#[inline]
pub unsafe fn is_heap_object_weak_smi_union(value: TaggedHeapObjectWeak) -> bool {
    CastTraitsImplUnion::<Union<Smi, Weak<FixedArray>>>::allow_from_smi_union_heap_object(value)
}

#[inline]
pub unsafe fn is_cleared_weak_value(value: TaggedClearedWeakValue) -> bool {
    CastTraitsImplUnion::<Union<Weak<FixedArray>, ByteArray>>::allow_from_fixed_array_weak_cleared_weak_value(value)
}

#[inline]
pub unsafe fn is_heap_object_read_only_fixed_array(
    value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
) -> bool {
    CastTraitsImplUnion::<Union<Weak<FixedArray>, ByteArray>>::allow_from_fixed_array_weak_heap_object_read_only(value)
}

#[inline]
pub unsafe fn is_smi(value: TaggedSmi) -> bool {
    CastTraitsImplUnion::<Union<Weak<FixedArray>, ByteArray>>::allow_from_fixed_array_weak_smi_tagged(value)
}

#[inline]
pub unsafe fn is_fixed_array_union_fixed_array(value: TaggedUnionFixedArrayWeakFixedArray) -> bool {
    CastTraitsImplUnion::<Union<Weak<FixedArray>, ByteArray>>::allow_from_fixed_array_weak_fixed_array_union(value)
}

#[inline]
pub unsafe fn is_smi_union_fixed_array(value: TaggedUnionFixedArrayWeakSmi) -> bool {
    CastTraitsImplUnion::<Union<Weak<FixedArray>, ByteArray>>::allow_from_fixed_array_weak_smi_union(value)
}

#[inline]
pub unsafe fn is_fixed_array_weak_fixed_array(value: TaggedUnionByteArrayWeakWeak) -> bool {
    CastTraitsImplUnion::<Union<Weak<FixedArray>, ByteArray>>::allow_from_fixed_array_weak_fixed_array_weak(value)
}

#[inline]
pub unsafe fn is_heap_object_weak_fixed_array(value: TaggedHeapObjectWeak) -> bool {
    CastTraitsImplUnion::<Union<Weak<FixedArray>, ByteArray>>::allow_from_fixed_array_weak_heap_object_weak(value)
}

#[inline]
pub unsafe fn is_fixed_array_union_fixed_array_2(value: TaggedUnionFixedArrayWeakFixedArray) -> bool {
    CastTraitsImplUnionFixedArrayWeak::allow_from_fixed_array_weak_byte_array_fixed_array_union(value)
}

#[inline]
pub unsafe fn is_fixed_array_weak_fixed_array_2(value: TaggedUnionByteArrayWeakWeak) -> bool {
    CastTraitsImplUnionFixedArrayWeak::allow_from_fixed_array_weak_byte_array_fixed_array_weak(value)
}

#[inline]
pub unsafe fn is_heap_object_weak_fixed_array_2(value: TaggedHeapObjectWeak) -> bool {
    CastTraitsImplUnionFixedArrayWeak::allow_from_fixed_array_weak_byte_array_heap_object(value)
}

/// `try_cast<T>(value, &out)` casts `value` to a tagged object of type `T` and
/// writes the value to `out`, returning true if the cast succeeded and false if
/// it failed.
#[inline]
pub unsafe fn try_cast_heap_object(value: TaggedHeapObject, out: *mut TaggedObject) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_heap_object(value) {
        return false;
    }
    *out = unchecked_cast_heap_object::<TaggedObject>(value);
    true
}

#[inline]
pub unsafe fn try_cast_heap_object_read_only(
    value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
    out: *mut TaggedObject,
) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_heap_object_read_only_object(value) {
        return false;
    }
    *out = unchecked_cast_heap_object_read_only::<TaggedObject>(value);
    true
}

#[inline]
pub unsafe fn try_cast_fixed_array(value: TaggedUnionFixedArrayWeakFixedArray, out: *mut TaggedObject) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_fixed_array_union_object(value) {
        return false;
    }
    *out = unchecked_cast_union::<Union<FixedArray, Weak<FixedArray>>, TaggedObject>(value);
    true
}

#[inline]
pub unsafe fn try_cast_heap_object_reference(
    value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    out: *mut TaggedObject,
) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_heap_object_reference(value) {
        return false;
    }
    *out = unchecked_cast_union::<HeapObjectReference, TaggedObject>(value);
    true
}

#[inline]
pub unsafe fn try_cast_heap_object_weak_object(value: TaggedHeapObjectWeak, out: *mut TaggedObject) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_heap_object_weak_object(value) {
        return false;
    }
    *out = unchecked_cast_heap_object_weak::<TaggedObject>(value);
    true
}

#[inline]
pub unsafe fn try_cast_heap_object_weak_smi(value: TaggedHeapObjectWeak, out: *mut TaggedSmi) -> bool {
    // See sbx_cast for why only TrustedObject, Smi, and Oddball are allowed.
    if !is_heap_object_weak_smi(value) {
        return false;
    }
    *out = unchecked_cast_heap_object_weak::<TaggedSmi>(value);
    true
}

/// Check if a value holder is null -- used for Cast DCHECKs, so that null
/// handles pass the check.
#[inline]
pub unsafe fn null_or_is_heap_object(value: TaggedHeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_heap_object(value)
}

#[inline]
pub unsafe fn null_or_is_heap_object_read_only(value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_heap_object_read_only_object(value)
}

#[inline]
pub unsafe fn null_or_is_fixed_array(value: TaggedUnionFixedArrayWeakFixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_fixed_array_union_object(value)
}

#[inline]
pub unsafe fn null_or_is_heap_object_reference(
    value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_heap_object_reference(value)
}

#[inline]
pub unsafe fn null_or_is_heap_object_weak_object(value: TaggedHeapObjectWeak) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_heap_object_weak_object(value)
}

#[inline]
pub unsafe fn null_or_is_heap_object_weak_smi(value: TaggedHeapObjectWeak) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    is_heap_object_weak_smi(value)
}

#[inline]
pub unsafe fn null_or_is_trusted_object(value: MaybeHandle<TrustedObject>) -> bool {
    let mut handle = Handle::<TrustedObject>::new();
    !value.to_handle(&raw mut handle) || is::<TrustedObject, TrustedByteArray, CastTraitsTrustedByteArray>(handle)
}

#[inline]
pub unsafe fn null_or_is_trusted_object_maybe_direct_handle(value: MaybeDirectHandle<TrustedObject>) -> bool {
    let mut handle = DirectHandle::<TrustedObject>::new();
    !value.to_handle(&raw mut handle)
        || is_direct_handle::<TrustedObject, TrustedByteArray, CastTraitsTrustedByteArray>(handle)
}

/// `sbx_cast<T>(value)` casts `value` to a tagged object of trusted type `T`,
/// with a sandbox-only dynamic type check ensuring that `value` is a tagged
/// object of type `T`. This is required for security when the object was
/// obtained from an untrusted source AND the TPT tag is shared among multiple
/// types (1:N mapping). Null-valued holders are allowed.
#[inline]
pub unsafe fn sbx_cast_maybe_direct_handle(
    value: MaybeDirectHandle<TrustedObject>,
) -> MaybeDirectHandle<TrustedByteArray> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `from` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    sbxcheck!(null_or_is_trusted_object_maybe_direct_handle(value), c"NullOrIs<To>(value)");
    unchecked_cast_maybe_direct_handle::<TrustedObject>(value)
}

#[inline]
pub unsafe fn sbx_cast_maybe_handle(value: MaybeHandle<TrustedObject>) -> MaybeHandle<TrustedByteArray> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `from` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    sbxcheck!(null_or_is_trusted_object(value), c"NullOrIs<To>(value)");
    unchecked_cast::<TrustedObject, TrustedByteArray>(value)
}

/// `outside_sandbox_cast<T>(value)` casts `value` from an untrusted static type to
/// a tagged object of trusted type `T`, with a sandbox-only check that `value`
/// lives outside of the sandbox followed by a dynamic type check ensuring that
/// `value` is of type `T`. Null-valued holders are allowed.
#[inline]
pub unsafe fn outside_sandbox_cast_direct_handle(
    value: DirectHandle<HeapObject>,
    loc: SourceLocation,
) -> DirectHandle<TrustedByteArray> {
    // Dereference the handle before SBXCHECK's DisallowSandboxAccess scope: if
    // `value` points to an in-sandbox object, `operator*`'s slow-DCHECK
    // validation reads its in-sandbox MemoryChunk header.
    if !value.is_null() {
        outside_sandbox_cast::<TrustedByteArray, CastTraitsTrustedByteArray>(value.deref_heap_object());
    }
    unchecked_cast_direct_handle::<HeapObject, TrustedByteArray>(value)
}

#[inline]
pub unsafe fn outside_sandbox_cast_maybe_direct_handle(
    value: MaybeDirectHandle<HeapObject>,
    loc: SourceLocation,
) -> MaybeDirectHandle<TrustedByteArray> {
    if !value.is_null() {
        outside_sandbox_cast::<TrustedByteArray, CastTraitsTrustedByteArray>(
            value.to_handle_checked().deref_heap_object(),
        );
    }
    unchecked_cast_maybe_direct_handle::<HeapObject>(value)
}

#[inline]
pub unsafe fn outside_sandbox_cast_maybe_handle(
    value: MaybeHandle<HeapObject>,
    loc: SourceLocation,
) -> MaybeHandle<TrustedByteArray> {
    if !value.base.is_null() {
        outside_sandbox_cast::<TrustedByteArray, CastTraitsTrustedByteArray>(
            value.to_handle_checked().deref_heap_object(),
        );
    }
    unchecked_cast::<HeapObject, TrustedByteArray>(value)
}

#[inline]
pub unsafe fn outside_sandbox_cast_handle(value: Handle<Object>, loc: SourceLocation) -> Handle<TrustedByteArray> {
    // Dereference the handle before SBXCHECK's DisallowSandboxAccess scope: if
    // `value` points to an in-sandbox object, `operator*`'s slow-DCHECK
    // validation reads its in-sandbox MemoryChunk header.
    if !value.base.is_null() {
        outside_sandbox_cast_tagged(value.deref_object());
    }
    handles::unchecked_cast::<Object, TrustedByteArray>(value)
}

#[inline]
pub unsafe fn outside_sandbox_cast_tagged(value: TaggedObject) -> Tagged<TrustedByteArray> {
    // Verify that `value` lives outside the sandbox before trusting its Map.
    sbxcheck!(outside_sandbox(value.base.ptr()), c"OutsideSandbox(value.ptr())");
    sbxcheck!(
        casting::is::<
            TaggedObject,
            CastTraitsImpl<TrustedByteArray>,
            Object,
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
        >(value),
        c"Is<To>(value)"
    );
    casting::unchecked_cast::<Tagged<TrustedByteArray>>(value)
}

/// `CheckedCast<T>(value)` casts `value` to a tagged object of type `T`,
/// with a always-on dynamic type check ensuring that `value` is a tagged object
/// of type `T`. Null-valued holders are allowed.
#[inline]
pub unsafe fn checked_cast_heap_object(value: TaggedHeapObject) -> TaggedObject {
    check!(null_or_is_heap_object(value), c"NullOrIs<To>(value)");
    unchecked_cast_heap_object::<TaggedObject>(value)
}

#[inline]
pub unsafe fn checked_cast_heap_object_read_only(
    value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
) -> TaggedObject {
    check!(null_or_is_heap_object_read_only(value), c"NullOrIs<To>(value)");
    unchecked_cast_heap_object_read_only::<TaggedObject>(value)
}

#[inline]
pub unsafe fn checked_cast_fixed_array(value: TaggedUnionFixedArrayWeakFixedArray) -> TaggedObject {
    check!(null_or_is_fixed_array(value), c"NullOrIs<To>(value)");
    unchecked_cast_union::<Union<FixedArray, Weak<FixedArray>>, TaggedObject>(value)
}

#[inline]
pub unsafe fn checked_cast_heap_object_reference(
    value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> TaggedObject {
    check!(null_or_is_heap_object_reference(value), c"NullOrIs<To>(value)");
    unchecked_cast_union::<HeapObjectReference, TaggedObject>(value)
}

#[inline]
pub unsafe fn checked_cast_heap_object_weak_object(value: TaggedHeapObjectWeak) -> TaggedObject {
    check!(null_or_is_heap_object_weak_object(value), c"NullOrIs<To>(value)");
    unchecked_cast_heap_object_weak::<TaggedObject>(value)
}

#[inline]
pub unsafe fn checked_cast_heap_object_weak_smi(value: TaggedHeapObjectWeak) -> TaggedSmi {
    check!(null_or_is_heap_object_weak_smi(value), c"NullOrIs<To>(value)");
    unchecked_cast_heap_object_weak::<TaggedSmi>(value)
}

impl CastTraitsImplUnion<JSAny> {
    #[inline]
    pub unsafe fn allow_from_js_any_cleared_weak_value(value: TaggedClearedWeakValue) -> bool {
        casting::is_cleared_weak_value::<Smi>(value)
            || (casting::is_cleared_weak_value::<HeapNumber>(value)
                || (casting::is_cleared_weak_value::<BigInt>(value)
                    || (casting::is_cleared_weak_value::<String>(value)
                        || (casting::is_cleared_weak_value::<Symbol>(value)
                            || (casting::is_cleared_weak_value::<Boolean>(value)
                                || (casting::is_cleared_weak_value::<Null>(value)
                                    || (casting::is_cleared_weak_value::<Undefined>(value)
                                        || casting::is_cleared_weak_value::<JSReceiver>(value))))))))
    }

    #[inline]
    pub unsafe fn allow_from_js_any_heap_object_read_only(
        value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
    ) -> bool {
        is_heap_object_read_only::<Smi, CastTraitsSmi, ()>(value)
            || (is_heap_object_read_only::<HeapNumber, CastTraitsHeapNumber, ()>(value)
                || (is_heap_object_read_only::<BigInt, CastTraitsBigInt, ()>(value)
                    || (is_heap_object_read_only::<String, CastTraitsString, ()>(value)
                        || (is_heap_object_read_only::<Symbol, CastTraitsSymbol, ()>(value)
                            || (is_heap_object_read_only::<Boolean, CastTraitsBoolean, ()>(value)
                                || (is_heap_object_read_only::<Null, CastTraitsNull, ()>(value)
                                    || (is_heap_object_read_only::<Undefined, CastTraitsUndefined, ()>(value)
                                        || is_heap_object_read_only::<JSReceiver, CastTraitsJSReceiver, ()>(
                                            value,
                                        ))))))))
    }

    #[inline]
    pub unsafe fn allow_from_js_any_smi(value: TaggedSmi) -> bool {
        casting::is_smi::<Smi, CastTraitsSmi, ()>(value)
            || (casting::is_smi::<HeapNumber, CastTraitsHeapNumber, ()>(value)
                || (casting::is_smi::<BigInt, CastTraitsBigInt, ()>(value)
                    || (casting::is_smi::<String, CastTraitsString, ()>(value)
                        || (casting::is_smi::<Symbol, CastTraitsSymbol, ()>(value)
                            || (casting::is_smi::<Boolean, CastTraitsBoolean, ()>(value)
                                || (casting::is_smi::<Null, CastTraitsNull, ()>(value)
                                    || (casting::is_smi::<Undefined, CastTraitsUndefined, ()>(value)
                                        || casting::is_smi::<JSReceiver, CastTraitsJSReceiver, ()>(value))))))))
    }

    #[inline]
    pub unsafe fn allow_from_js_any_fixed_array(value: TaggedUnionFixedArrayWeakFixedArray) -> bool {
        is_smi_union::<Union<FixedArray, Weak<FixedArray>>>(value)
            || (is_fixed_array::<HeapNumber, CastTraitsHeapNumber, ()>(value)
                || (is_fixed_array::<BigInt, CastTraitsBigInt, ()>(value)
                    || (is_fixed_array::<String, CastTraitsString, ()>(value)
                        || (is_fixed_array::<Symbol, CastTraitsSymbol, ()>(value)
                            || (is_fixed_array::<Boolean, CastTraitsBoolean, ()>(value)
                                || (is_fixed_array::<Null, CastTraitsNull, ()>(value)
                                    || (is_fixed_array::<Undefined, CastTraitsUndefined, ()>(value)
                                        || is_fixed_array::<JSReceiver, CastTraitsJSReceiver, ()>(value))))))))
    }

    #[inline]
    pub unsafe fn allow_from_js_any_heap_object_weak(value: TaggedHeapObjectWeak) -> bool {
        is_heap_object_weak_smi(value)
            || (is_heap_object_weak::<HeapNumber, CastTraitsHeapNumber, ()>(value)
                || (is_heap_object_weak::<BigInt, CastTraitsBigInt, ()>(value)
                    || (is_heap_object_weak::<String, CastTraitsString, ()>(value)
                        || (is_heap_object_weak::<Symbol, CastTraitsSymbol, ()>(value)
                            || (is_heap_object_weak::<Boolean, CastTraitsBoolean, ()>(value)
                                || (is_heap_object_weak::<Null, CastTraitsNull, ()>(value)
                                    || (is_heap_object_weak::<Undefined, CastTraitsUndefined, ()>(value)
                                        || is_heap_object_weak::<JSReceiver, CastTraitsJSReceiver, ()>(value))))))))
    }
}

impl CastTraitsImplUnion<JSPrimitive> {
    #[inline]
    pub unsafe fn allow_from_js_primitive_cleared_weak_value(value: TaggedClearedWeakValue) -> bool {
        casting::is_cleared_weak_value::<Smi>(value)
            || (casting::is_cleared_weak_value::<HeapNumber>(value)
                || (casting::is_cleared_weak_value::<BigInt>(value)
                    || (casting::is_cleared_weak_value::<String>(value)
                        || (casting::is_cleared_weak_value::<Symbol>(value)
                            || (casting::is_cleared_weak_value::<Boolean>(value)
                                || (casting::is_cleared_weak_value::<Null>(value)
                                    || casting::is_cleared_weak_value::<Undefined>(value)))))))
    }

    #[inline]
    pub unsafe fn allow_from_js_primitive_heap_object_read_only(
        value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
    ) -> bool {
        is_heap_object_read_only::<Smi, CastTraitsSmi, ()>(value)
            || (is_heap_object_read_only::<HeapNumber, CastTraitsHeapNumber, ()>(value)
                || (is_heap_object_read_only::<BigInt, CastTraitsBigInt, ()>(value)
                    || (is_heap_object_read_only::<String, CastTraitsString, ()>(value)
                        || (is_heap_object_read_only::<Symbol, CastTraitsSymbol, ()>(value)
                            || (is_heap_object_read_only::<Boolean, CastTraitsBoolean, ()>(value)
                                || (is_heap_object_read_only::<Null, CastTraitsNull, ()>(value)
                                    || is_heap_object_read_only::<Undefined, CastTraitsUndefined, ()>(value)))))))
    }

    #[inline]
    pub unsafe fn allow_from_js_primitive_smi(value: TaggedSmi) -> bool {
        casting::is_smi::<Smi, CastTraitsSmi, ()>(value)
            || (casting::is_smi::<HeapNumber, CastTraitsHeapNumber, ()>(value)
                || (casting::is_smi::<BigInt, CastTraitsBigInt, ()>(value)
                    || (casting::is_smi::<String, CastTraitsString, ()>(value)
                        || (casting::is_smi::<Symbol, CastTraitsSymbol, ()>(value)
                            || (casting::is_smi::<Boolean, CastTraitsBoolean, ()>(value)
                                || (casting::is_smi::<Null, CastTraitsNull, ()>(value)
                                    || casting::is_smi::<Undefined, CastTraitsUndefined, ()>(value)))))))
    }

    #[inline]
    pub unsafe fn allow_from_js_primitive_fixed_array(value: TaggedUnionFixedArrayWeakFixedArray) -> bool {
        is_smi_union::<Union<FixedArray, Weak<FixedArray>>>(value)
            || (is_fixed_array::<HeapNumber, CastTraitsHeapNumber, ()>(value)
                || (is_fixed_array::<BigInt, CastTraitsBigInt, ()>(value)
                    || (is_fixed_array::<String, CastTraitsString, ()>(value)
                        || (is_fixed_array::<Symbol, CastTraitsSymbol, ()>(value)
                            || (is_fixed_array::<Boolean, CastTraitsBoolean, ()>(value)
                                || (is_fixed_array::<Null, CastTraitsNull, ()>(value)
                                    || is_fixed_array::<Undefined, CastTraitsUndefined, ()>(value)))))))
    }

    #[inline]
    pub unsafe fn allow_from_js_primitive_heap_object_weak(value: TaggedHeapObjectWeak) -> bool {
        is_heap_object_weak_smi(value)
            || (is_heap_object_weak::<HeapNumber, CastTraitsHeapNumber, ()>(value)
                || (is_heap_object_weak::<BigInt, CastTraitsBigInt, ()>(value)
                    || (is_heap_object_weak::<String, CastTraitsString, ()>(value)
                        || (is_heap_object_weak::<Symbol, CastTraitsSymbol, ()>(value)
                            || (is_heap_object_weak::<Boolean, CastTraitsBoolean, ()>(value)
                                || (is_heap_object_weak::<Null, CastTraitsNull, ()>(value)
                                    || is_heap_object_weak::<Undefined, CastTraitsUndefined, ()>(value)))))))
    }
}

impl CastTraitsImplUnion<MaybeObject> {
    #[inline]
    pub unsafe fn allow_from_maybe_object_cleared_weak_value(value: TaggedClearedWeakValue) -> bool {
        casting::is_cleared_weak_value::<Smi>(value)
            || (casting::is_cleared_weak_value::<HeapObject>(value)
                || casting::is::<
                    TaggedClearedWeakValue,
                    CastTraitsImplWeak<Weak<HeapObject>>,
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
                >(value))
    }

    #[inline]
    pub unsafe fn allow_from_maybe_object_heap_object_read_only(
        value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
    ) -> bool {
        is_heap_object_read_only::<Smi, CastTraitsSmi, ()>(value)
            || (is_heap_object_read_only::<HeapObject, CastTraitsHeapObject, ()>(value)
                || casting::is::<
                    TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
                    CastTraitsImplWeak<Weak<HeapObject>>,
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
                >(value))
    }

    #[inline]
    pub unsafe fn allow_from_maybe_object_smi(value: TaggedSmi) -> bool {
        casting::is_smi::<Smi, CastTraitsSmi, ()>(value)
            || (casting::is_smi::<HeapObject, CastTraitsHeapObject, ()>(value)
                || casting::is::<
                    TaggedSmi,
                    CastTraitsImplWeak<Weak<HeapObject>>,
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
                >(value))
    }

    #[inline]
    pub unsafe fn allow_from_maybe_object_fixed_array_union(value: TaggedUnionFixedArrayWeakFixedArray) -> bool {
        is_smi_union::<Union<FixedArray, Weak<FixedArray>>>(value)
            || (is_fixed_array::<HeapObject, CastTraitsHeapObject, ()>(value)
                || is_weak_fixed_array_union::<HeapObject, CastTraitsHeapObject>(value))
    }

    #[inline]
    pub unsafe fn allow_from_maybe_object_smi_union(value: TaggedUnionFixedArrayWeakSmi) -> bool {
        is_smi_union::<Union<Smi, Weak<FixedArray>>>(value)
            || (is_union_union::<
                Union<Smi, Weak<FixedArray>>,
                HeapObject,
                CastTraitsHeapObject,
                TaggedObject,
                (),
                Smi,
                FixedArray,
            >(value)
                || is_weak_tagged::<Union<Smi, Weak<FixedArray>>, HeapObject, CastTraitsHeapObject>(value))
    }

    #[inline]
    pub unsafe fn allow_from_maybe_object_fixed_array_weak(value: TaggedUnionByteArrayWeakWeak) -> bool {
        is_smi_union::<Union<Weak<FixedArray>, Weak<ByteArray>>>(value)
            || (is_union_union::<
                Union<Weak<FixedArray>, Weak<ByteArray>>,
                HeapObject,
                CastTraitsHeapObject,
                TaggedHeapObject,
                (),
                FixedArray,
                ByteArray,
            >(value)
                || is_weak_fixed_array_weak::<HeapObject, CastTraitsHeapObject>(value))
    }

    #[inline]
    pub unsafe fn allow_from_maybe_object_heap_object_weak(value: TaggedHeapObjectWeak) -> bool {
        is_heap_object_weak_smi(value)
            || (is_heap_object_weak::<HeapObject, CastTraitsHeapObject, ()>(value)
                || is_weak_heap_object::<HeapObject, CastTraitsHeapObject>(value))
    }
}

impl CastTraitsImplUnion<Union<Smi, Weak<FixedArray>>> {
    #[inline]
    pub unsafe fn allow_from_smi_union_fixed_array_union(value: TaggedUnionFixedArrayWeakFixedArray) -> bool {
        is_smi_union::<Union<FixedArray, Weak<FixedArray>>>(value)
            || is_weak_fixed_array_union::<FixedArray, CastTraitsFixedArray>(value)
    }

    #[inline]
    pub unsafe fn allow_from_smi_union_fixed_array_weak(value: TaggedUnionByteArrayWeakWeak) -> bool {
        is_smi_union::<Union<Weak<FixedArray>, Weak<ByteArray>>>(value)
            || is_weak_fixed_array_weak::<FixedArray, CastTraitsFixedArray>(value)
    }

    #[inline]
    pub unsafe fn allow_from_smi_union_heap_object(value: TaggedHeapObjectWeak) -> bool {
        is_heap_object_weak_smi(value) || is_weak_heap_object::<FixedArray, CastTraitsFixedArray>(value)
    }
}

impl CastTraitsImplUnion<Union<Weak<FixedArray>, ByteArray>> {
    #[inline]
    pub unsafe fn allow_from_fixed_array_weak_cleared_weak_value(value: TaggedClearedWeakValue) -> bool {
        casting::is::<
            TaggedClearedWeakValue,
            CastTraitsImplWeak<Weak<FixedArray>>,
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
            || casting::is_cleared_weak_value::<ByteArray>(value)
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_weak_heap_object_read_only(
        value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
    ) -> bool {
        casting::is::<
            TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
            CastTraitsImplWeak<Weak<FixedArray>>,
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
            || is_heap_object_read_only::<ByteArray, CastTraitsByteArray, ()>(value)
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_weak_smi_tagged(value: TaggedSmi) -> bool {
        casting::is::<
            TaggedSmi,
            CastTraitsImplWeak<Weak<FixedArray>>,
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
            || casting::is_smi::<ByteArray, CastTraitsByteArray, ()>(value)
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_weak_fixed_array_union(value: TaggedUnionFixedArrayWeakFixedArray) -> bool {
        is_weak_fixed_array_union::<FixedArray, CastTraitsFixedArray>(value)
            || is_fixed_array::<ByteArray, CastTraitsByteArray, ()>(value)
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_weak_smi_union(value: TaggedUnionFixedArrayWeakSmi) -> bool {
        is_weak_tagged::<Union<Smi, Weak<FixedArray>>, FixedArray, CastTraitsFixedArray>(value)
            || is_union_union::<
                Union<Smi, Weak<FixedArray>>,
                ByteArray,
                CastTraitsByteArray,
                TaggedObject,
                (),
                Smi,
                FixedArray,
            >(value)
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_weak_fixed_array_weak(value: TaggedUnionByteArrayWeakWeak) -> bool {
        is_weak_fixed_array_weak::<FixedArray, CastTraitsFixedArray>(value)
            || is_union_union::<
                Union<Weak<FixedArray>, Weak<ByteArray>>,
                ByteArray,
                CastTraitsByteArray,
                TaggedHeapObject,
                (),
                FixedArray,
                ByteArray,
            >(value)
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_weak_heap_object_weak(value: TaggedHeapObjectWeak) -> bool {
        is_weak_heap_object::<FixedArray, CastTraitsFixedArray>(value)
            || is_heap_object_weak::<ByteArray, CastTraitsByteArray, ()>(value)
    }
}

impl CastTraitsImplUnionFixedArrayWeak {
    #[inline]
    pub unsafe fn allow_from_fixed_array_weak_byte_array_fixed_array_union(
        value: TaggedUnionFixedArrayWeakFixedArray,
    ) -> bool {
        is_weak_fixed_array_union::<FixedArray, CastTraitsFixedArray>(value)
            || is_weak_fixed_array_union::<ByteArray, CastTraitsByteArray>(value)
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_weak_byte_array_fixed_array_weak(value: TaggedUnionByteArrayWeakWeak) -> bool {
        is_weak_fixed_array_weak::<FixedArray, CastTraitsFixedArray>(value)
            || is_weak_fixed_array_weak::<ByteArray, CastTraitsByteArray>(value)
    }

    #[inline]
    pub unsafe fn allow_from_fixed_array_weak_byte_array_heap_object(value: TaggedHeapObjectWeak) -> bool {
        is_weak_heap_object::<FixedArray, CastTraitsFixedArray>(value)
            || is_weak_heap_object::<ByteArray, CastTraitsByteArray>(value)
    }
}

impl CastTraitsImplClearedWeakValue {
    #[inline]
    pub unsafe fn allow_from_cleared_weak_value(value: TaggedClearedWeakValue) -> bool { value.base.is_cleared_weak() }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { value.base.is_cleared_strong() }

    #[inline]
    pub unsafe fn allow_from_object(value: TaggedObject) -> bool { value.base.is_cleared_strong() }

    #[inline]
    pub unsafe fn allow_from_heap_object_read_only(
        value: TaggedReadOnly<ReadOnly<HeapObject>, TaggedHeapObject>,
    ) -> bool {
        value.base.base.is_cleared_strong()
    }

    #[inline]
    pub unsafe fn allow_from_smi(value: TaggedSmi) -> bool { value.base.is_cleared_strong() }

    #[inline]
    pub unsafe fn allow_from_smi_union(value: TaggedUnion<Union<Smi, FixedArray>, TaggedObject>) -> bool {
        value.base.base.is_cleared_strong()
    }

    #[inline]
    pub unsafe fn allow_from_heap_object_weak(value: TaggedHeapObjectWeak) -> bool { value.base.is_cleared_weak() }
}
