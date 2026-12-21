// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/name-inl.h, src/objects/name.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicNameHash, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE,
    __cxx_atomic_base_impl,
};
use crate::lib::optional::optional_2;
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_2, BIT_FIELD_MASK_4, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_26, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4,
    BitField,
};
use crate::src::common::globals::{ACQUIRE_LOAD, AcquireLoadTag, MAX_UINT32, PtrComprCageBase, ReleaseStoreTag};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::{CastTraitsHeapObject, CastTraitsImpl, cast, cast_ptr, is_2, is_heap_object, try_cast};
use crate::src::objects::heap_object::{
    CastTraitsInternalizedString, CastTraitsSymbol, HeapObject, eq_tagged_impl, is_internalized_string_heap_object,
    is_symbol_heap_object,
};
use crate::src::objects::instance_type::{IS_NOT_INTERNALIZED_MASK, IS_NOT_STRING_MASK, STRING_TAG, kNotInternalizedTag};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::string::{InternalizedString, SharedStringAccessGuardIfNeeded, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::Union;
use crate::src::roots::roots::get_read_only_roots;
use rt::{Place as _, Ptr, Text as _};

/// The privateness kind of a symbol.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PrivateSymbolKind {
    /// Public == not private.
    ///
    /// This will be well-known symbols (e.g. Symbol.iterator) and user-generated
    /// symbols (e.g. new Symbol). Keyed lookup works the same as for strings.
    Public,
    // The remaining symbol kinds are private. Private symbols can only be used to
    // designate own properties of objects.
    /// Internal private symbols, used by V8 for various reasons, e.g. as pseudo
    /// names for transitions, or storing internal slots.
    ///
    /// Internal symbols do not throw on missing property access.
    Internal,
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
    FieldName,
    /// Brand symbols are similar to private field name symbols, but are used for
    /// validating access to private methods and storing information about the
    /// private methods.
    ///
    /// This is an optimisation relative to the spec, which would insert one
    /// private symbol per name onto the instance. Brands are expected to behave
    /// the same as private field names, aside from not being directly accessible
    /// from user code, and not emitted in lists of private fields.
    Brand,
}

impl PrivateSymbolKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Brand as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Name {
    pub base: PrimitiveHeapObject,
    pub raw_hash_field: AtomicNameHash,
}

rt::derives!(Name, base: PrimitiveHeapObject);
// Empty hash and forwarding indices can not be used as hash.
const _: () = assert!((Name::EMPTY_HASH_FIELD & Name::HASH_NOT_COMPUTED_MASK) != 0);
// Check that MAX_CACHED_ARRAY_INDEX_LENGTH + 1 is a power of two so we
// could use a mask to test if the length of string is less than or equal to
// MAX_CACHED_ARRAY_INDEX_LENGTH.
const _: () = assert!(
    Name::MAX_CACHED_ARRAY_INDEX_LENGTH + 1 > 0
        && ((Name::MAX_CACHED_ARRAY_INDEX_LENGTH + 1) & (Name::MAX_CACHED_ARRAY_INDEX_LENGTH + 1 - 1)) == 0,
    "(kMaxCachedArrayIndexLength + 1) must be power of two"
);

/// Mask constant for checking if a name has a computed hash code and the type
/// of information stored in the hash field. The least significant bit
/// indicates whether the value can be used as a hash (i.e. different values
/// imply different strings).
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HashFieldType {
    Hash = 2,
    IntegerIndex = 0,
    ForwardingIndex = 1,
    Empty = 3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameHash {
    pub base: BitFieldGroup<NameHash, u32>,
}

rt::derives!(NameHash, base: BitFieldGroup<NameHash, u32>);

impl Name {
    #[inline]
    pub unsafe fn raw_hash_field(&self) -> u32 {
        AtomicBaseFalse::<NameHash, __cxx_atomic_base_impl<NameHash>>::load(&self.raw_hash_field, MEMORY_ORDER_RELAXED)
            .to_value()
    }

    #[inline]
    pub unsafe fn raw_hash_field_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> u32 {
        AtomicBaseFalse::<NameHash, __cxx_atomic_base_impl<NameHash>>::load(&self.raw_hash_field, MEMORY_ORDER_ACQUIRE)
            .to_value()
    }

    #[inline]
    pub unsafe fn set_raw_hash_field(&self, hash: u32) {
        AtomicBaseFalse::<NameHash, __cxx_atomic_base_impl<NameHash>>::store(
            &self.raw_hash_field,
            NameHash::new(hash),
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn set_raw_hash_field_with_release_store_tag(&self, hash: u32, p2: ReleaseStoreTag) {
        AtomicBaseFalse::<NameHash, __cxx_atomic_base_impl<NameHash>>::store(
            &self.raw_hash_field,
            NameHash::new(hash),
            MEMORY_ORDER_RELEASE,
        );
    }
}

impl HashFieldType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::Empty as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Name {
    /// Array index strings this short can keep their index in the hash field.
    pub const MAX_CACHED_ARRAY_INDEX_LENGTH: i32 = 7;

    pub const MAX_ARRAY_INDEX: u32 = MAX_UINT32 - 1;

    /// Maximum number of characters to consider when trying to convert a string
    /// value into an array index.
    pub const MAX_ARRAY_INDEX_SIZE: i32 = 10;

    /// Maximum number of characters in a string that can possibly be an
    /// "integer index" in the spec sense, i.e. a canonical representation of a
    /// number in the range up to MAX_SAFE_INTEGER. We parse these into a size_t,
    /// so the size of that type also factors in as a limit: 10 characters per
    /// 32 bits of size_t width.
    pub const MAX_INTEGER_INDEX_SIZE: i32 = 16;

    /// For strings which are array indexes the hash value has the string length
    /// mixed into the hash, mainly to avoid a hash value of zero which would be
    /// the case for the string '0'. 24 bits are used for the array index value.
    pub const ARRAY_INDEX_VALUE_BITS: i32 = 24;
}

impl NameHash {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

impl Name {
    pub const HASH_NOT_COMPUTED_MASK: i32 = 1;

    /// Value of empty hash field indicating that the hash is not computed.
    pub const EMPTY_HASH_FIELD: i32 = 3;

    pub const DOES_NOT_CONTAIN_CACHED_ARRAY_INDEX_MASK: u32 = (!(Self::MAX_CACHED_ARRAY_INDEX_LENGTH as u32)
        << BIT_FIELD_SHIFT_26)
        | <BitField<HashFieldType, 0, 2>>::MASK_HASH_FIELD_TYPE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Symbol {
    pub base: Name,
    pub flags: SymbolFlags,
    pub description: TaggedMember<Union<String, Undefined>>,
}

rt::derives!(Symbol, base: Name);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolFlags {
    pub base: BitFieldGroup<SymbolFlags, u32>,
}

rt::derives!(SymbolFlags, base: BitFieldGroup<SymbolFlags, u32>);

impl SymbolFlags {
    #[inline]
    pub unsafe fn private_symbol_kind(self) -> PrivateSymbolKind { self.get::<PrivateSymbolKind, 0, 2, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_private_symbol_kind(self, value: PrivateSymbolKind) -> Self {
        self.with::<PrivateSymbolKind, 0, 2, { <BitField<PrivateSymbolKind, 0, 2>>::MASK_PRIVATE_SYMBOL_KIND }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

impl Symbol {
    #[inline]
    pub unsafe fn flags(&self) -> SymbolFlags { self.flags }

    #[inline]
    pub unsafe fn set_flags(&self, value: SymbolFlags) { self.m().flags = value; }
}

rt::forward!(SymbolFlags as New<u32>: new(p1: u32) -> Self = Self::new);

impl Symbol {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn description(&self) -> TaggedUnion<Union<String, Undefined>> { self.description.load_2() }

    #[inline]
    pub unsafe fn set_description(&self, value: TaggedUnion<Union<String, Undefined>>, mode: WriteBarrierMode) {
        self.description.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    /// [is_well_known_symbol]: Whether this is a spec-defined well-known symbol,
    /// or not. Well-known symbols do not throw when an access check fails during
    /// a load.
    #[inline]
    pub unsafe fn is_well_known_symbol(&self) -> bool {
        self.flags().get::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn set_is_well_known_symbol(&self, value: bool) {
        self.set_flags(
            self.flags()
                .with::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_2 }, 0, 0>(value),
        );
    }

    /// [is_in_public_symbol_table]: Whether this is a symbol created by
    /// Symbol.for. Calling Symbol.keyFor on such a symbol simply needs
    /// to return the attached name.
    #[inline]
    pub unsafe fn is_in_public_symbol_table(&self) -> bool {
        self.flags().get::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_in_public_symbol_table(&self, value: bool) {
        self.set_flags(
            self.flags()
                .with::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_3 }, 0, 0>(value),
        );
    }

    /// [is_interesting_symbol]: Whether this is an "interesting symbol", which
    /// is a well-known symbol like @@toStringTag that's often looked up on
    /// random objects but is usually not present. See Name::IsInterestingSymbol()
    /// for a detailed description.
    #[inline]
    pub unsafe fn is_interesting_symbol(&self) -> bool {
        self.flags().get::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn set_is_interesting_symbol(&self, value: bool) {
        self.set_flags(
            self.flags()
                .with::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_4 }, 0, 0>(value),
        );
    }

    /// [is_any_private]: Whether this is any kind of private symbol.
    #[inline]
    pub unsafe fn is_any_private(&self) -> bool { !matches!(self.private_symbol_kind(), PrivateSymbolKind::Public) }

    #[inline]
    pub unsafe fn set_private_symbol_kind(&self, kind: PrivateSymbolKind) {
        self.set_flags(self.flags().with_private_symbol_kind(kind));
    }

    /// [is_private_internal]: Whether this is an internal private symbol.
    #[inline]
    pub unsafe fn is_private_internal(&self) -> bool {
        matches!(self.private_symbol_kind(), PrivateSymbolKind::Internal)
    }

    /// [is_private_brand]: Whether this is a brand symbol.
    #[inline]
    pub unsafe fn is_private_brand(&self) -> bool { matches!(self.private_symbol_kind(), PrivateSymbolKind::Brand) }

    #[inline]
    pub unsafe fn private_symbol_kind(&self) -> PrivateSymbolKind { self.flags().private_symbol_kind() }

    /// [is_any_private_name]: Whether this is any private name (either field name
    /// or brand).
    #[inline]
    pub unsafe fn is_any_private_name(&self) -> bool {
        self.private_symbol_kind() as u8 >= PrivateSymbolKind::FieldName as u8
    }
}

#[inline(always)]
pub unsafe fn is_public_symbol(obj: TaggedObject) -> bool {
    let mut symbol = <Tagged<Symbol>>::new();
    try_cast::<Symbol, Object, _, _, CastTraitsImpl<Symbol>, CastTraitsSymbol, (), _, CastTraitsSymbol, (), _, _, _, _>(
        obj,
        symbol.p(),
    ) && !symbol.is_any_private()
}

#[inline(always)]
pub unsafe fn is_private_symbol(obj: TaggedObject) -> bool {
    let mut symbol = <Tagged<Symbol>>::new();
    try_cast::<Symbol, Object, _, _, CastTraitsImpl<Symbol>, CastTraitsSymbol, (), _, CastTraitsSymbol, (), _, _, _, _>(
        obj,
        symbol.p(),
    ) && symbol.is_any_private()
}

#[inline(always)]
pub unsafe fn is_unique_name(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_unique_name_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_unique_name_heap_object(obj: TaggedHeapObject) -> bool {
    is_internalized_string_heap_object(obj) || is_symbol_heap_object(obj)
}

#[inline]
pub unsafe fn is_unique_name_name(obj: Tagged<Name>) -> bool {
    let type_ = obj.map().instance_type() as u32;
    let result = (type_ & (IS_NOT_STRING_MASK | IS_NOT_INTERNALIZED_MASK)) != (STRING_TAG | kNotInternalizedTag);
    // DCHECK_IMPLIES(result, obj->has_hash_code());
    result
}

impl Name {
    /// Equality operations.
    #[inline]
    pub unsafe fn equals(&self, other: Tagged<Self>) -> bool {
        if eq_tagged_impl(other.base.base, self.base.base.p()) {
            return true;
        }
        if (is_heap_object::<InternalizedString, CastTraitsInternalizedString>(self.base.base.p())
            && is_2::<InternalizedString, _, _, CastTraitsInternalizedString, _>(other))
            || is_heap_object::<Symbol, CastTraitsSymbol>(self.base.base.p())
            || is_2::<Symbol, _, _, CastTraitsSymbol, _>(other)
        {
            return false;
        }
        cast_ptr::<String, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug()).slow_equals(cast::<
            String,
            Self,
            _,
            _,
        >(other))
    }

    #[inline]
    pub unsafe fn equals_isolate(isolate: Ptr<Isolate>, one: DirectHandle<Self>, two: DirectHandle<Self>) -> bool {
        if one.is_identical_to_direct_handle(two) {
            return true;
        }
        if (is_internalized_string_heap_object(one.deref().base)
            && is_internalized_string_heap_object(two.deref().base))
            || is_symbol_heap_object(one.deref().base)
            || is_symbol_heap_object(two.deref().base)
        {
            return false;
        }
        String::slow_equals_isolate(isolate, cast::<String, Self, _, _>(one), cast::<String, Self, _, _>(two))
    }

    #[inline]
    pub unsafe fn is_hash_field_computed(raw_hash_field: u32) -> bool {
        (raw_hash_field & Self::HASH_NOT_COMPUTED_MASK as u32) == 0
    }

    #[inline]
    pub unsafe fn is_hash(raw_hash_field: u32) -> bool {
        matches!(<BitField<HashFieldType, 0, 2>>::decode(raw_hash_field), HashFieldType::Hash)
    }

    #[inline]
    pub unsafe fn is_integer_index(raw_hash_field: u32) -> bool {
        matches!(<BitField<HashFieldType, 0, 2>>::decode(raw_hash_field), HashFieldType::IntegerIndex)
    }

    #[inline]
    pub unsafe fn is_forwarding_index(raw_hash_field: u32) -> bool {
        matches!(<BitField<HashFieldType, 0, 2>>::decode(raw_hash_field), HashFieldType::ForwardingIndex)
    }

    #[inline]
    pub unsafe fn is_internalized_forwarding_index(raw_hash_field: u32) -> bool {
        matches!(<BitField<HashFieldType, 0, 2>>::decode(raw_hash_field), HashFieldType::ForwardingIndex)
            && <BitField<bool, 2, 1>>::decode::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>(raw_hash_field)
    }

    #[inline]
    pub unsafe fn is_external_forwarding_index(raw_hash_field: u32) -> bool {
        matches!(<BitField<HashFieldType, 0, 2>>::decode(raw_hash_field), HashFieldType::ForwardingIndex)
            && <BitField<bool, 3, 1>>::decode::<{ <BitField<bool, 3, 1>>::MASK_BOOL }>(raw_hash_field)
    }

    #[inline]
    // DCHECK_NE(type, HashFieldType::ForwardingIndex);
    pub unsafe fn create_hash_field_value(hash: u32, type_: HashFieldType) -> u32 {
        BitField::<u32, 2, 30, u32>::encode::<{ BitField::<u32, 2, 30, u32>::MAX }, { BIT_FIELD_SHIFT_2 }>(
            hash & BitField::<u32, 2, 30, u32>::MAX,
        ) | <BitField<HashFieldType, 0, 2>>::encode(type_)
    }

    #[inline]
    pub unsafe fn create_internalized_forwarding_index(index: u32) -> u32 {
        BitField::<u32, 4, 28, u32>::encode::<{ BitField::<u32, 4, 28, u32>::MAX }, { BIT_FIELD_SHIFT_4 }>(index)
            | <BitField<bool, 3, 1>>::encode::<{ BIT_FIELD_SHIFT_3 }>(false)
            | <BitField<bool, 2, 1>>::encode::<{ BIT_FIELD_SHIFT_2 }>(true)
            | <BitField<HashFieldType, 0, 2>>::encode(HashFieldType::ForwardingIndex)
    }

    #[inline]
    pub unsafe fn create_external_forwarding_index(index: u32) -> u32 {
        BitField::<u32, 4, 28, u32>::encode::<{ BitField::<u32, 4, 28, u32>::MAX }, { BIT_FIELD_SHIFT_4 }>(index)
            | <BitField<bool, 3, 1>>::encode::<{ BIT_FIELD_SHIFT_3 }>(true)
            | <BitField<bool, 2, 1>>::encode::<{ BIT_FIELD_SHIFT_2 }>(false)
            | <BitField<HashFieldType, 0, 2>>::encode(HashFieldType::ForwardingIndex)
    }

    /// Tells whether the hash code has been computed.
    /// Note: Use try_get_hash() whenever you want to use the hash, instead of a
    /// combination of HashHashCode() and hash() for thread-safety.
    #[inline]
    pub unsafe fn has_hash_code(&self) -> bool {
        let field = self.raw_hash_field();
        Self::is_hash_field_computed(field) || Self::is_forwarding_index(field)
    }

    #[inline]
    pub unsafe fn has_external_forwarding_index(&self, p1: AcquireLoadTag) -> bool {
        Self::is_external_forwarding_index(self.raw_hash_field_with_acquire_load_tag(ACQUIRE_LOAD))
    }

    #[inline]
    pub unsafe fn get_raw_hash_from_forwarding_table(&self, raw_hash: u32) -> u32 {
        rt::dcheck!(Self::is_forwarding_index(raw_hash));
        // TODO(pthier): Add parameter for isolate so we don't need to calculate it.
        let isolate = Isolate::Current();
        let index = BitField::<u32, 4, 28, u32>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>(raw_hash) as i32;
        isolate.string_forwarding_table().get_raw_hash(PtrComprCageBase::from_isolate(isolate), index)
    }

    /// The value returned is always a computed hash, even if the value stored is
    /// a forwarding index.
    #[inline]
    pub unsafe fn ensure_raw_hash(&self) -> u32 { self.ensure_raw_hash_with_out_one_byte_content(Ptr::null()) }

    /// If `out_one_byte_content` is non-null and the hasher actually scans the
    /// content here, it is set to whether the content fits in one byte. Stays
    /// untouched on the early-return paths (hash already computed, hashed via
    /// the forwarding table, length > MAX_HASH_CALC_LENGTH).
    #[inline]
    pub unsafe fn ensure_raw_hash_with_out_one_byte_content(&self, out_one_byte_content: Ptr<optional_2<bool>>) -> u32 {
        // Fast case: has hash code already been computed?
        let field = self.raw_hash_field_with_acquire_load_tag(ACQUIRE_LOAD);
        if Self::is_hash_field_computed(field) {
            return field;
        }
        // The computed hash might be stored in the forwarding table.
        if Self::is_forwarding_index(field) {
            return self.get_raw_hash_from_forwarding_table(field);
        }
        // Slow case: compute hash code and set it. Has to be a string.
        cast_ptr::<String, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug())
            .compute_and_set_raw_hash_with_out_one_byte_content(out_one_byte_content)
    }

    #[inline]
    pub unsafe fn ensure_raw_hash_with_access_guard(&self, access_guard: Ptr<SharedStringAccessGuardIfNeeded>) -> u32 {
        // Fast case: has hash code already been computed?
        let field = self.raw_hash_field_with_acquire_load_tag(ACQUIRE_LOAD);
        if Self::is_hash_field_computed(field) {
            return field;
        }
        // The computed hash might be stored in the forwarding table.
        if Self::is_forwarding_index(field) {
            return self.get_raw_hash_from_forwarding_table(field);
        }
        // Slow case: compute hash code and set it. Has to be a string.
        cast_ptr::<String, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug())
            .compute_and_set_raw_hash_with_access_guard(access_guard, Ptr::null())
    }

    #[inline]
    pub unsafe fn raw_hash(&self) -> u32 {
        let field = self.raw_hash_field_with_acquire_load_tag(ACQUIRE_LOAD);
        if Self::is_forwarding_index(field) {
            return self.get_raw_hash_from_forwarding_table(field);
        }
        field
    }

    /// Returns a hash value used for the property table. Ensures that the hash
    /// value is computed.
    ///
    /// The overload without SharedStringAccessGuardIfNeeded can only be called on
    /// the main thread.
    #[inline]
    pub unsafe fn ensure_hash(&self) -> u32 {
        BitField::<u32, 2, 30, u32>::decode::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>(self.ensure_raw_hash())
    }

    #[inline]
    pub unsafe fn ensure_hash_with_access_guard(&self, access_guard: Ptr<SharedStringAccessGuardIfNeeded>) -> u32 {
        BitField::<u32, 2, 30, u32>::decode::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>(
            self.ensure_raw_hash_with_access_guard(access_guard),
        )
    }

    /// Returns a hash value used for the property table (same as Hash()), assumes
    /// the hash is already computed.
    #[inline]
    pub unsafe fn hash(&self) -> u32 {
        let field = self.raw_hash_field_with_acquire_load_tag(ACQUIRE_LOAD);
        if !Self::is_hash_field_computed(field) {
            rt::dcheck!(Self::is_forwarding_index(field));
            return BitField::<u32, 2, 30, u32>::decode::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>(
                self.get_raw_hash_from_forwarding_table(field),
            );
        }
        BitField::<u32, 2, 30, u32>::decode::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>(field)
    }

    /// Returns true if the hash has been computed, and sets the computed hash
    /// as out-parameter.
    #[inline]
    pub unsafe fn try_get_hash(&self, hash: Ptr<u32>) -> bool {
        let field = self.raw_hash_field_with_acquire_load_tag(ACQUIRE_LOAD);
        if Self::is_hash_field_computed(field) {
            *hash.m() = BitField::<u32, 2, 30, u32>::decode::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>(field);
            return true;
        }
        if Self::is_forwarding_index(field) {
            *hash.m() = BitField::<u32, 2, 30, u32>::decode::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>(
                self.get_raw_hash_from_forwarding_table(field),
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
    pub unsafe fn is_interesting<IsolateT: Copy>(&self, isolate: Ptr<IsolateT>) -> bool {
        // TODO(ishell): consider using ReadOnlyRoots::is_name_for_protector() trick for
        // these strings and interesting symbols.
        if is_heap_object::<Symbol, CastTraitsSymbol>(self.base.base.p())
            && cast_ptr::<Symbol, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug()).is_interesting_symbol()
        {
            return true;
        }
        let roots = get_read_only_roots();
        let this_tagged = Tagged::from_ptr(self.p());
        this_tagged.base.base.eq(roots.to_json_string().base.base.base)
            || this_tagged.base.base.eq(roots.get_string().base.base.base)
            || this_tagged.base.base.eq(roots.then_string().base.base.base)
    }

    /// If the name is private, it can only name own properties. This is any
    /// private kind, see PrivateSymbolKind.
    #[inline]
    pub unsafe fn is_any_private(&self) -> bool {
        is_heap_object::<Symbol, CastTraitsSymbol>(self.base.base.p())
            && cast_ptr::<Symbol, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug()).is_any_private()
    }

    #[inline]
    pub unsafe fn is_private_internal(&self) -> bool {
        is_heap_object::<Symbol, CastTraitsSymbol>(self.base.base.p())
            && cast_ptr::<Symbol, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug()).is_private_internal()
    }

    #[inline]
    pub unsafe fn is_any_private_name(&self) -> bool {
        is_heap_object::<Symbol, CastTraitsSymbol>(self.base.base.p())
            && cast_ptr::<Symbol, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug()).is_any_private_name()
    }

    #[inline]
    pub unsafe fn is_private_brand(&self) -> bool {
        let is_private_brand = is_heap_object::<Symbol, CastTraitsSymbol>(self.base.base.p())
            && cast_ptr::<Symbol, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug()).is_private_brand();
        rt::dcheck!(!is_private_brand || self.is_any_private_name());
        is_private_brand
    }

    #[inline]
    pub unsafe fn contains_cached_array_index(raw_hash_field: u32) -> bool {
        (raw_hash_field & Self::DOES_NOT_CONTAIN_CACHED_ARRAY_INDEX_MASK) == 0
    }
}
