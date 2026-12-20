// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/name-inl.h, src/objects/name.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr_atomic_d82f7, __atomic_base_Hash_0};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::bit_field::{
    BitField_FastIterableState_0_2, BitField_PromiseState_0_2, BitField_bool_2_1, BitField_bool_3_1, BitField_bool_4_1,
    BitField_u32_2_30, BitField_u32_4_28, base_kMask_d2c8d, base_kMask_faa4e, base_kShift_148a0, base_kShift_185f4,
    base_kShift_26d4c, base_kShift_39a91, base_kShift_e82a8,
};
use crate::src::common::globals::{AcquireLoadTag, PtrComprCageBase, ReleaseStoreTag, kAcquireLoad, kMaxUInt32};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{
    Cast_569, Is_InternalizedString, Is_Symbol, TryCast_HeapObject_Object_Tagged, TryCast_Symbol_Object_Tagged,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1, internal_Is_T_202_c8723,
    internal_Is_T_202_cc3fb,
};
use crate::src::objects::heap_object::{
    HeapObject, IsInternalizedString_Tagged_HeapObject, IsSymbol_Tagged_HeapObject, op_eq_TaggedImpl_1_usize,
};
use crate::src::objects::instance_type::{kIsNotInternalizedMask, kIsNotStringMask, kNotInternalizedTag, kStringTag};
use crate::src::objects::map::Map;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::string::{SharedStringAccessGuardIfNeeded, String_};
use crate::src::objects::string_forwarding_table::StringForwardingTable;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Union_String__Undefined, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::TaggedMember_Union_String__Undefined;
use crate::src::roots::roots::GetReadOnlyRoots;

impl Symbol {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn description(this: *const Self) -> Tagged_Union_String__Undefined {
        (*this).description_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_description(this: *mut Self, value: Tagged_Union_String__Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_String__Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).description_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    /// [is_well_known_symbol]: Whether this is a spec-defined well-known symbol,
    /// or not. Well-known symbols do not throw when an access check fails during
    /// a load.
    #[inline]
    pub unsafe fn is_well_known_symbol(this: *const Self) -> bool {
        Self::flags(this).base.internal_get_const_64_fa84f::<2, { BitField_bool_2_1::base_kMask_79836 }>()
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn set_is_well_known_symbol(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .internal_with_bool_const_70_2a735::<2, { BitField_bool_2_1::base_kMask_79836 }, { base_kShift_e82a8 }>(
                    value,
                ),
        );
    }

    /// [is_in_public_symbol_table]: Whether this is a symbol created by
    /// Symbol.for. Calling Symbol.keyFor on such a symbol simply needs
    /// to return the attached name.
    #[inline]
    pub unsafe fn is_in_public_symbol_table(this: *const Self) -> bool {
        Self::flags(this).base.internal_get_const_64_fa84f::<3, { BitField_bool_3_1::base_kMask_5ca20 }>()
    }

    #[inline]
    pub unsafe fn set_is_in_public_symbol_table(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .internal_with_bool_const_70_2a735::<3, { BitField_bool_3_1::base_kMask_5ca20 }, { base_kShift_26d4c }>(
                    value,
                ),
        );
    }

    /// [is_interesting_symbol]: Whether this is an "interesting symbol", which
    /// is a well-known symbol like @@toStringTag that's often looked up on
    /// random objects but is usually not present. See Name::IsInterestingSymbol()
    /// for a detailed description.
    #[inline]
    pub unsafe fn is_interesting_symbol(this: *const Self) -> bool {
        Self::flags(this).base.internal_get_const_64_fa84f::<4, { BitField_bool_4_1::base_kMask_3af7d }>()
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn set_is_interesting_symbol(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .internal_with_bool_const_70_2a735::<4, { BitField_bool_4_1::base_kMask_3af7d }, { base_kShift_148a0 }>(
                    value,
                ),
        );
    }

    /// [is_any_private]: Whether this is any kind of private symbol.
    #[inline]
    pub unsafe fn is_any_private(this: *const Self) -> bool {
        Self::private_symbol_kind(this) != private_symbol_kind::kPublic
    }

    #[inline]
    pub unsafe fn set_private_symbol_kind(this: *mut Self, kind: PrivateSymbolKind) {
        Self::set_flags(this, Self::flags(this).with_private_symbol_kind(kind));
    }

    /// [is_private_internal]: Whether this is an internal private symbol.
    #[inline]
    pub unsafe fn is_private_internal(this: *const Self) -> bool {
        Self::private_symbol_kind(this) == private_symbol_kind::kInternal
    }

    /// [is_private_brand]: Whether this is a brand symbol.
    #[inline]
    pub unsafe fn is_private_brand(this: *const Self) -> bool {
        Self::private_symbol_kind(this) == private_symbol_kind::kBrand
    }

    #[inline]
    pub unsafe fn private_symbol_kind(this: *const Self) -> PrivateSymbolKind {
        Self::flags(this).private_symbol_kind()
    }

    /// [is_any_private_name]: Whether this is any private name (either field name
    /// or brand).
    #[inline]
    pub unsafe fn is_any_private_name(this: *const Self) -> bool {
        Self::private_symbol_kind(this) >= private_symbol_kind::kFieldName
    }
}

#[inline(always)]
pub unsafe fn IsPublicSymbol(obj: Tagged_Object) -> bool {
    let mut symbol = <internal_Tagged_c3d49<Symbol>>::new();
    TryCast_Symbol_Object_Tagged(obj, &raw mut symbol) && !Symbol::is_any_private(symbol.op_arrow())
}

#[inline(always)]
pub unsafe fn IsPrivateSymbol(obj: Tagged_Object) -> bool {
    let mut symbol = <internal_Tagged_c3d49<Symbol>>::new();
    TryCast_Symbol_Object_Tagged(obj, &raw mut symbol) && Symbol::is_any_private(symbol.op_arrow())
}

#[inline(always)]
pub unsafe fn IsUniqueName_Tagged_Object(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsUniqueName_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsUniqueName_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    IsInternalizedString_Tagged_HeapObject(obj) || IsSymbol_Tagged_HeapObject(obj)
}

#[inline]
pub unsafe fn IsUniqueName(obj: internal_Tagged_c3d49<Name>) -> bool {
    let type_ = Map::instance_type(HeapObject::map(obj.op_arrow() as *const HeapObject).op_arrow()) as u32;
    let result = (type_ & (kIsNotStringMask | kIsNotInternalizedMask)) != (kStringTag | kNotInternalizedTag);
    result
}

impl Name {
    /// Equality operations.
    #[inline]
    pub unsafe fn Equals(this: *mut Self, other: internal_Tagged_c3d49<Self>) -> bool {
        if op_eq_TaggedImpl_1_usize(other.base.base, &raw const (*this).base.base) {
            return true;
        }
        if (Is_InternalizedString(&raw const (*this).base.base) && internal_Is_T_202_cc3fb::<Self>(other))
            || Is_Symbol(&raw const (*this).base.base)
            || internal_Is_T_202_c8723::<Self>(other)
        {
            return false;
        }
        String_::SlowEquals(
            Cast_569::<Self, String_>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            internal_Cast_T_SourceLocation_520_d1ea1::<Self, String_>(other, SourceLocation::CurrentIfDebug()),
        )
    }

    #[inline]
    pub unsafe fn Equals_Isolate_ptr(isolate: *mut Isolate, one: DirectHandle<Self>, two: DirectHandle<Self>) -> bool {
        if one.is_identical_to_711::<Self>(two) {
            return true;
        }
        if (IsInternalizedString_Tagged_HeapObject(one.internal_op_deref_const_6bcd5().base)
            && IsInternalizedString_Tagged_HeapObject(two.internal_op_deref_const_6bcd5().base))
            || IsSymbol_Tagged_HeapObject(one.internal_op_deref_const_6bcd5().base)
            || IsSymbol_Tagged_HeapObject(two.internal_op_deref_const_6bcd5().base)
        {
            return false;
        }
        String_::SlowEquals_Isolate_ptr(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Self, String_>(one, SourceLocation::CurrentIfDebug()),
            internal_Cast_T_SourceLocation_520_cef79::<Self, String_>(two, SourceLocation::CurrentIfDebug()),
        )
    }

    #[inline]
    pub unsafe fn IsHashFieldComputed(raw_hash_field: u32) -> bool {
        (raw_hash_field & Self::kHashNotComputedMask as u32) == 0
    }

    #[inline]
    pub unsafe fn IsHash(raw_hash_field: u32) -> bool {
        BitField_PromiseState_0_2::base_decode_u32_f0a0f::<
            { BitField_PromiseState_0_2::base_kMask_83093 },
            { base_kShift_185f4 },
        >(raw_hash_field)
            == name_hash_field_type::kHash
    }

    #[inline]
    pub unsafe fn IsIntegerIndex(raw_hash_field: u32) -> bool {
        BitField_PromiseState_0_2::base_decode_u32_f0a0f::<
            { BitField_PromiseState_0_2::base_kMask_83093 },
            { base_kShift_185f4 },
        >(raw_hash_field)
            == name_hash_field_type::kIntegerIndex
    }

    #[inline]
    pub unsafe fn IsForwardingIndex(raw_hash_field: u32) -> bool {
        BitField_PromiseState_0_2::base_decode_u32_f0a0f::<
            { BitField_PromiseState_0_2::base_kMask_83093 },
            { base_kShift_185f4 },
        >(raw_hash_field)
            == name_hash_field_type::kForwardingIndex
    }

    #[inline]
    pub unsafe fn IsInternalizedForwardingIndex(raw_hash_field: u32) -> bool {
        BitField_PromiseState_0_2::base_decode_u32_f0a0f::<
            { BitField_PromiseState_0_2::base_kMask_83093 },
            { base_kShift_185f4 },
        >(raw_hash_field)
            == name_hash_field_type::kForwardingIndex
            && BitField_bool_2_1::base_decode_u32_37bc9::<{ BitField_bool_2_1::base_kMask_79836 }>(raw_hash_field)
    }

    #[inline]
    pub unsafe fn IsExternalForwardingIndex(raw_hash_field: u32) -> bool {
        BitField_PromiseState_0_2::base_decode_u32_f0a0f::<
            { BitField_PromiseState_0_2::base_kMask_83093 },
            { base_kShift_185f4 },
        >(raw_hash_field)
            == name_hash_field_type::kForwardingIndex
            && BitField_bool_3_1::base_decode_u32_37bc9::<{ BitField_bool_3_1::base_kMask_5ca20 }>(raw_hash_field)
    }

    #[inline]
    pub unsafe fn CreateHashFieldValue(hash: u32, type_: Name_HashFieldType) -> u32 {
        BitField_u32_2_30::base_encode_u32_83011::<{ BitField_u32_2_30::base_kMax_dfe65 }, { base_kShift_e82a8 }>(
            hash & BitField_u32_2_30::base_kMax_dfe65,
        ) | BitField_PromiseState_0_2::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(type_)
    }

    #[inline]
    pub unsafe fn CreateInternalizedForwardingIndex(index: u32) -> u32 {
        BitField_u32_4_28::base_encode_u32_83011::<{ BitField_u32_4_28::base_kMax_6151a }, { base_kShift_148a0 }>(index)
            | BitField_bool_3_1::base_encode_bool_2f93b::<{ base_kShift_26d4c }>(false)
            | BitField_bool_2_1::base_encode_bool_2f93b::<{ base_kShift_e82a8 }>(true)
            | BitField_PromiseState_0_2::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(
                name_hash_field_type::kForwardingIndex,
            )
    }

    #[inline]
    pub unsafe fn CreateExternalForwardingIndex(index: u32) -> u32 {
        BitField_u32_4_28::base_encode_u32_83011::<{ BitField_u32_4_28::base_kMax_6151a }, { base_kShift_148a0 }>(index)
            | BitField_bool_3_1::base_encode_bool_2f93b::<{ base_kShift_26d4c }>(true)
            | BitField_bool_2_1::base_encode_bool_2f93b::<{ base_kShift_e82a8 }>(false)
            | BitField_PromiseState_0_2::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(
                name_hash_field_type::kForwardingIndex,
            )
    }

    /// Tells whether the hash code has been computed.
    /// Note: Use TryGetHash() whenever you want to use the hash, instead of a
    /// combination of HashHashCode() and hash() for thread-safety.
    #[inline]
    pub unsafe fn HasHashCode(this: *const Self) -> bool {
        let field = Self::raw_hash_field(this);
        Self::IsHashFieldComputed(field) || Self::IsForwardingIndex(field)
    }

    #[inline]
    pub unsafe fn HasExternalForwardingIndex(this: *const Self, p1: AcquireLoadTag) -> bool {
        Self::IsExternalForwardingIndex(Self::raw_hash_field_AcquireLoadTag(this, kAcquireLoad))
    }

    #[inline]
    pub unsafe fn GetRawHashFromForwardingTable(this: *const Self, raw_hash: u32) -> u32 {
        // TODO(pthier): Add parameter for isolate so we don't need to calculate it.
        let isolate = Isolate::Current();
        let index =
            BitField_u32_4_28::base_decode_u32_f0a0f::<{ base_kMask_d2c8d }, { base_kShift_148a0 }>(raw_hash) as i32;
        StringForwardingTable::GetRawHash(
            Isolate::string_forwarding_table(isolate),
            PtrComprCageBase::new_Isolate_ptr(isolate),
            index,
        )
    }

    /// The value returned is always a computed hash, even if the value stored is
    /// a forwarding index.
    #[inline]
    pub unsafe fn EnsureRawHash(this: *mut Self) -> u32 {
        Self::EnsureRawHash_optional_bool_ptr(this, std::ptr::null_mut::<__Cr_optional_15d95<bool>>())
    }

    /// If `out_one_byte_content` is non-null and the hasher actually scans the
    /// content here, it is set to whether the content fits in one byte. Stays
    /// untouched on the early-return paths (hash already computed, hashed via
    /// the forwarding table, length > kMaxHashCalcLength).
    #[inline]
    pub unsafe fn EnsureRawHash_optional_bool_ptr(
        this: *mut Self,
        out_one_byte_content: *mut __Cr_optional_15d95<bool>,
    ) -> u32 {
        // Fast case: has hash code already been computed?
        let field = Self::raw_hash_field_AcquireLoadTag(this, kAcquireLoad);
        if Self::IsHashFieldComputed(field) {
            return field;
        }
        // The computed hash might be stored in the forwarding table.
        if Self::IsForwardingIndex(field) {
            return Self::GetRawHashFromForwardingTable(this, field);
        }
        // Slow case: compute hash code and set it. Has to be a string.
        String_::ComputeAndSetRawHash_optional_bool_ptr(
            Cast_569::<Self, String_>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            out_one_byte_content,
        )
    }

    #[inline]
    pub unsafe fn EnsureRawHash_SharedStringAccessGuardIfNeeded_ref(
        this: *mut Self,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> u32 {
        // Fast case: has hash code already been computed?
        let field = Self::raw_hash_field_AcquireLoadTag(this, kAcquireLoad);
        if Self::IsHashFieldComputed(field) {
            return field;
        }
        // The computed hash might be stored in the forwarding table.
        if Self::IsForwardingIndex(field) {
            return Self::GetRawHashFromForwardingTable(this, field);
        }
        // Slow case: compute hash code and set it. Has to be a string.
        String_::ComputeAndSetRawHash_SharedStringAccessGuardIfNeeded_ref(
            Cast_569::<Self, String_>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            access_guard,
            std::ptr::null_mut::<__Cr_optional_15d95<bool>>(),
        )
    }

    #[inline]
    pub unsafe fn RawHash(this: *mut Self) -> u32 {
        let field = Self::raw_hash_field_AcquireLoadTag(this, kAcquireLoad);
        if Self::IsForwardingIndex(field) {
            return Self::GetRawHashFromForwardingTable(this, field);
        }
        field
    }

    /// Returns a hash value used for the property table. Ensures that the hash
    /// value is computed.
    ///
    /// The overload without SharedStringAccessGuardIfNeeded can only be called on
    /// the main thread.
    #[inline]
    pub unsafe fn EnsureHash(this: *mut Self) -> u32 {
        BitField_u32_2_30::base_decode_u32_f0a0f::<{ base_kMask_faa4e }, { base_kShift_e82a8 }>(Self::EnsureRawHash(
            this,
        ))
    }

    #[inline]
    pub unsafe fn EnsureHash_SharedStringAccessGuardIfNeeded_ref(
        this: *mut Self,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> u32 {
        BitField_u32_2_30::base_decode_u32_f0a0f::<{ base_kMask_faa4e }, { base_kShift_e82a8 }>(
            Self::EnsureRawHash_SharedStringAccessGuardIfNeeded_ref(this, access_guard),
        )
    }

    /// Returns a hash value used for the property table (same as Hash()), assumes
    /// the hash is already computed.
    #[inline]
    pub unsafe fn hash(this: *const Self) -> u32 {
        let field = Self::raw_hash_field_AcquireLoadTag(this, kAcquireLoad);
        if !Self::IsHashFieldComputed(field) {
            return BitField_u32_2_30::base_decode_u32_f0a0f::<{ base_kMask_faa4e }, { base_kShift_e82a8 }>(
                Self::GetRawHashFromForwardingTable(this, field),
            );
        }
        BitField_u32_2_30::base_decode_u32_f0a0f::<{ base_kMask_faa4e }, { base_kShift_e82a8 }>(field)
    }

    /// Returns true if the hash has been computed, and sets the computed hash
    /// as out-parameter.
    #[inline]
    pub unsafe fn TryGetHash(this: *const Self, hash: *mut u32) -> bool {
        let field = Self::raw_hash_field_AcquireLoadTag(this, kAcquireLoad);
        if Self::IsHashFieldComputed(field) {
            *hash = BitField_u32_2_30::base_decode_u32_f0a0f::<{ base_kMask_faa4e }, { base_kShift_e82a8 }>(field);
            return true;
        }
        if Self::IsForwardingIndex(field) {
            *hash = BitField_u32_2_30::base_decode_u32_f0a0f::<{ base_kMask_faa4e }, { base_kShift_e82a8 }>(
                Self::GetRawHashFromForwardingTable(this, field),
            );
            return true;
        }
        false
    }

    /// An "interesting" is a well-known symbol or string, like @@toStringTag,
    /// @@toJSON, that's often looked up on random objects but is usually not
    /// present. We optimize this by setting a flag on the object's map when such
    /// symbol properties are added, so we can optimize lookups on objects
    /// that don't have the flag.
    #[inline]
    pub unsafe fn IsInteresting(this: *mut Self, isolate: *mut Isolate) -> bool {
        // TODO(ishell): consider using ReadOnlyRoots::IsNameForProtector() trick for
        // these strings and interesting symbols.
        if Is_Symbol(&raw const (*this).base.base)
            && Symbol::is_interesting_symbol(
                Cast_569::<Self, Symbol>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            )
        {
            return true;
        }
        let roots = GetReadOnlyRoots();
        let this_tagged = <internal_Tagged_c3d49<Self>>::new_T(this);
        this_tagged.base.base.op_eq::<1>(roots.toJSON_string().base.base.base)
            || this_tagged.base.base.op_eq::<1>(roots.get_string().base.base.base)
            || this_tagged.base.base.op_eq::<1>(roots.then_string().base.base.base)
    }

    /// If the name is private, it can only name own properties. This is any
    /// private kind, see PrivateSymbolKind.
    #[inline]
    pub unsafe fn IsAnyPrivate(this: *mut Self) -> bool {
        Is_Symbol(&raw const (*this).base.base)
            && Symbol::is_any_private(Cast_569::<Self, Symbol>(this, SourceLocation::CurrentIfDebug()).op_arrow())
    }

    #[inline]
    pub unsafe fn IsPrivateInternal(this: *mut Self) -> bool {
        Is_Symbol(&raw const (*this).base.base)
            && Symbol::is_private_internal(Cast_569::<Self, Symbol>(this, SourceLocation::CurrentIfDebug()).op_arrow())
    }

    #[inline]
    pub unsafe fn IsAnyPrivateName(this: *mut Self) -> bool {
        Is_Symbol(&raw const (*this).base.base)
            && Symbol::is_any_private_name(Cast_569::<Self, Symbol>(this, SourceLocation::CurrentIfDebug()).op_arrow())
    }

    #[inline]
    pub unsafe fn IsPrivateBrand(this: *mut Self) -> bool {
        let is_private_brand = Is_Symbol(&raw const (*this).base.base)
            && Symbol::is_private_brand(Cast_569::<Self, Symbol>(this, SourceLocation::CurrentIfDebug()).op_arrow());
        is_private_brand
    }

    #[inline]
    pub unsafe fn ContainsCachedArrayIndex(raw_hash_field: u32) -> bool {
        (raw_hash_field & Self::kDoesNotContainCachedArrayIndexMask) == 0
    }
}

/// The privateness kind of a symbol.
pub type PrivateSymbolKind = u8;
pub mod private_symbol_kind {
    /// Public == not private.
    ///
    /// This will be well-known symbols (e.g. Symbol.iterator) and user-generated
    /// symbols (e.g. new Symbol). Keyed lookup works the same as for strings.
    pub const kPublic: u8 = 0;
    // The remaining symbol kinds are private. Private symbols can only be used to
    // designate own properties of objects.

    /// Internal private symbols, used by V8 for various reasons, e.g. as pseudo
    /// names for transitions, or storing internal slots.
    ///
    /// Internal symbols do not throw on missing property access.
    pub const kInternal: u8 = 1;
    /// Private field name symbols represent private fields in classes, i.e.
    ///
    ///   class C {
    ///     #private = 1;
    ///     get_value() {
    ///       return this.#private;
    ///     }
    ///   }
    ///
    /// Private names throw on missing property access.
    pub const kFieldName: u8 = 2;
    /// Brand symbols are similar to private field name symbols, but are used for
    /// validating access to private methods and storing information about the
    /// private methods.
    ///
    /// This is an optimisation relative to the spec, which would insert one
    /// private symbol per name onto the instance. Brands are expected to behave
    /// the same as private field names, aside from not being directly accessible
    /// from user code, and not emitted in lists of private fields.
    pub const kBrand: u8 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Name {
    pub base: PrimitiveHeapObject,
    pub raw_hash_field_: __Cr_atomic_d82f7<Name_Hash, __atomic_base_Hash_0>,
}
// Empty hash and forwarding indices can not be used as hash.
const _: () = assert!((Name::kEmptyHashField & Name::kHashNotComputedMask) != 0);

impl Name {
    #[inline]
    pub unsafe fn raw_hash_field(this: *const Self) -> u32 {
        __atomic_base_Hash_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).raw_hash_field_.base,
            memory_order_relaxed,
        )
        .base
        .to_u32()
    }

    #[inline]
    pub unsafe fn raw_hash_field_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> u32 {
        __atomic_base_Hash_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).raw_hash_field_.base,
            memory_order_acquire,
        )
        .base
        .to_u32()
    }

    #[inline]
    pub unsafe fn set_raw_hash_field(this: *mut Self, hash: u32) {
        __atomic_base_Hash_0::store(&raw mut (*this).raw_hash_field_.base, Name_Hash::new(hash), memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn set_raw_hash_field_ReleaseStoreTag(this: *mut Self, hash: u32, p2: ReleaseStoreTag) {
        __atomic_base_Hash_0::store(&raw mut (*this).raw_hash_field_.base, Name_Hash::new(hash), memory_order_release);
    }
}

/// Mask constant for checking if a name has a computed hash code and the type
/// of information stored in the hash field. The least significant bit
/// indicates whether the value can be used as a hash (i.e. different values
/// imply different strings).
pub type Name_HashFieldType = u32;
pub mod name_hash_field_type {
    pub const kHash: u32 = 2;
    pub const kIntegerIndex: u32 = 0;
    pub const kForwardingIndex: u32 = 1;
    pub const kEmpty: u32 = 3;
}

impl Name {
    /// Array index strings this short can keep their index in the hash field.
    pub const kMaxCachedArrayIndexLength: i32 = 7;

    pub const kMaxArrayIndex: u32 = kMaxUInt32 - 1;

    /// Maximum number of characters to consider when trying to convert a string
    /// value into an array index.
    pub const kMaxArrayIndexSize: i32 = 10;

    /// Maximum number of characters in a string that can possibly be an
    /// "integer index" in the spec sense, i.e. a canonical representation of a
    /// number in the range up to MAX_SAFE_INTEGER. We parse these into a size_t,
    /// so the size of that type also factors in as a limit: 10 characters per
    /// 32 bits of size_t width.
    pub const kMaxIntegerIndexSize: i32 = 16;

    /// For strings which are array indexes the hash value has the string length
    /// mixed into the hash, mainly to avoid a hash value of zero which would be
    /// the case for the string '0'. 24 bits are used for the array index value.
    pub const kArrayIndexValueBits: i32 = 24;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Name_Hash {
    pub base: BitFieldGroup<Name_Hash, u32>,
}

impl Name_Hash {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }
}

impl Name {
    pub const kHashNotComputedMask: i32 = 1;

    /// Value of empty hash field indicating that the hash is not computed.
    pub const kEmptyHashField: i32 = 3;

    pub const kDoesNotContainCachedArrayIndexMask: u32 =
        (!(Self::kMaxCachedArrayIndexLength as u32) << base_kShift_39a91) | BitField_PromiseState_0_2::base_kMask_83093;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Symbol {
    pub base: Name,
    pub flags_: Symbol_Flags,
    pub description_: TaggedMember_Union_String__Undefined,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Symbol_Flags {
    pub base: BitFieldGroup<Symbol_Flags, u32>,
}

impl Symbol_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn private_symbol_kind(self) -> PrivateSymbolKind {
        self.base.internal_get_const_64_83407::<0, 2, { BitField_FastIterableState_0_2::base_kMask_c29f6 }, { base_kShift_185f4 }>()
    }

    #[inline]
    pub unsafe fn with_private_symbol_kind(self, value: PrivateSymbolKind) -> Self {
        self.base.with_BitField_PrivateSymbolKind_0_2(value)
    }
}

impl Symbol {
    #[inline]
    pub unsafe fn flags(this: *const Self) -> Symbol_Flags { (*this).flags_ }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: Symbol_Flags) { (*this).flags_ = value; }
}
