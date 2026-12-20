// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/name-inl.h, src/objects/name.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::src::base::bit_field::{
    BitField_HashFieldType_0_2, BitField_bool_2_1, BitField_bool_3_1, BitField_u32_26_6, BitField_u32_2_30,
    BitField_u32_4_28,
};
use crate::src::common::globals::{AcquireLoadTag, PtrComprCageBase, ReleaseStoreTag, kAcquireLoad, kMaxUInt32};
use crate::src::copies::lib::__atomic::atomic::{__atomic_base_Hash_0, atomic_Hash};
use crate::src::copies::lib::__optional::optional::optional_bool;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle_Name;
use crate::src::objects::bit_field_group::{BitFieldGroup_Hash_u32, internal_BitFieldGroup_Flags_u32_f38a5};
use crate::src::objects::casting::{
    Cast_String__Name, Cast_String__Name_DirectHandle, Cast_String__Name_Tagged, Cast_Symbol_Name,
    Is_InternalizedString, Is_InternalizedString_Name, Is_Symbol, Is_Symbol_Name, TryCast_HeapObject_Object_Tagged,
    TryCast_Symbol_Object_Tagged,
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
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Name, Tagged_Object, Tagged_Symbol, Tagged_Union_String__Undefined,
};
use crate::src::objects::tagged_field::TaggedMember_Union_String__Undefined;
use crate::src::roots::roots::GetReadOnlyRoots;

impl Symbol {
    #[inline]
    pub unsafe fn description(this: *const Self) -> Tagged_Union_String__Undefined { (*this).description_.load() }

    #[inline]
    pub unsafe fn set_description(this: *mut Self, value: Tagged_Union_String__Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_String__Undefined::store(
            &raw mut (*this).description_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn is_well_known_symbol(this: *const Self) -> bool { Self::flags(this).base.get_BitField_bool_2_1() }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn set_is_well_known_symbol(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).base.with_BitField_bool_2_1(value));
    }

    #[inline]
    pub unsafe fn is_in_public_symbol_table(this: *const Self) -> bool {
        Self::flags(this).base.get_BitField_bool_3_1()
    }

    #[inline]
    pub unsafe fn set_is_in_public_symbol_table(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).base.with_BitField_bool_3_1(value));
    }

    #[inline]
    pub unsafe fn is_interesting_symbol(this: *const Self) -> bool { Self::flags(this).base.get_BitField_bool_4_1() }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn set_is_interesting_symbol(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).base.with_BitField_bool_4_1(value));
    }

    #[inline]
    pub unsafe fn is_any_private(this: *const Self) -> bool {
        Self::private_symbol_kind(this) != private_symbol_kind::kPublic
    }

    #[inline]
    pub unsafe fn set_private_symbol_kind(this: *mut Self, kind: PrivateSymbolKind) {
        Self::set_flags(this, Self::flags(this).with_private_symbol_kind(kind));
    }

    #[inline]
    pub unsafe fn is_private_internal(this: *const Self) -> bool {
        Self::private_symbol_kind(this) == private_symbol_kind::kInternal
    }

    #[inline]
    pub unsafe fn is_private_brand(this: *const Self) -> bool {
        Self::private_symbol_kind(this) == private_symbol_kind::kBrand
    }

    #[inline]
    pub unsafe fn private_symbol_kind(this: *const Self) -> PrivateSymbolKind {
        Self::flags(this).private_symbol_kind()
    }

    #[inline]
    pub unsafe fn is_any_private_name(this: *const Self) -> bool {
        Self::private_symbol_kind(this) >= private_symbol_kind::kFieldName
    }
}

#[inline(always)]
pub unsafe fn IsPublicSymbol(obj: Tagged_Object) -> bool {
    let mut symbol = Tagged_Symbol::new();
    TryCast_Symbol_Object_Tagged(obj, &raw mut symbol) && !Symbol::is_any_private(symbol.op_arrow())
}

#[inline(always)]
pub unsafe fn IsPrivateSymbol(obj: Tagged_Object) -> bool {
    let mut symbol = Tagged_Symbol::new();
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
pub unsafe fn IsUniqueName(obj: Tagged_Name) -> bool {
    let type_ = Map::instance_type(HeapObject::map(&raw const (*obj.op_arrow()).base.base).op_arrow()) as u32;
    let result: bool = (type_ & (kIsNotStringMask | kIsNotInternalizedMask)) != (kStringTag | kNotInternalizedTag);
    result
}

impl Name {
    #[inline]
    pub unsafe fn Equals(this: *mut Self, other: Tagged_Name) -> bool {
        if op_eq_TaggedImpl_1_usize(other.base.base, &raw const (*this).base.base) {
            return true;
        }
        if (Is_InternalizedString(&raw const (*this).base.base) && Is_InternalizedString_Name(other))
            || Is_Symbol(&raw const (*this).base.base)
            || Is_Symbol_Name(other)
        {
            return false;
        }
        String_::SlowEquals(
            Cast_String__Name(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            Cast_String__Name_Tagged(other, SourceLocation::CurrentIfDebug()),
        )
    }

    #[inline]
    pub unsafe fn Equals_Isolate_ptr(isolate: *mut Isolate, one: DirectHandle_Name, two: DirectHandle_Name) -> bool {
        if one.is_identical_to_Name(two) {
            return true;
        }
        if (IsInternalizedString_Tagged_HeapObject(one.op_deref().base)
            && IsInternalizedString_Tagged_HeapObject(two.op_deref().base))
            || IsSymbol_Tagged_HeapObject(one.op_deref().base)
            || IsSymbol_Tagged_HeapObject(two.op_deref().base)
        {
            return false;
        }
        String_::SlowEquals_Isolate_ptr(
            isolate,
            Cast_String__Name_DirectHandle(one, SourceLocation::CurrentIfDebug()),
            Cast_String__Name_DirectHandle(two, SourceLocation::CurrentIfDebug()),
        )
    }

    // static
    #[inline]
    pub unsafe fn IsHashFieldComputed(raw_hash_field: u32) -> bool {
        (raw_hash_field & Self::kHashNotComputedMask as u32) == 0
    }

    // static
    #[inline]
    pub unsafe fn IsHash(raw_hash_field: u32) -> bool {
        BitField_HashFieldType_0_2::decode(raw_hash_field) == name_hash_field_type::kHash
    }

    // static
    #[inline]
    pub unsafe fn IsIntegerIndex(raw_hash_field: u32) -> bool {
        BitField_HashFieldType_0_2::decode(raw_hash_field) == name_hash_field_type::kIntegerIndex
    }

    // static
    #[inline]
    pub unsafe fn IsForwardingIndex(raw_hash_field: u32) -> bool {
        BitField_HashFieldType_0_2::decode(raw_hash_field) == name_hash_field_type::kForwardingIndex
    }

    // static
    #[inline]
    pub unsafe fn IsInternalizedForwardingIndex(raw_hash_field: u32) -> bool {
        BitField_HashFieldType_0_2::decode(raw_hash_field) == name_hash_field_type::kForwardingIndex
            && BitField_bool_2_1::decode(raw_hash_field)
    }

    // static
    #[inline]
    pub unsafe fn IsExternalForwardingIndex(raw_hash_field: u32) -> bool {
        BitField_HashFieldType_0_2::decode(raw_hash_field) == name_hash_field_type::kForwardingIndex
            && BitField_bool_3_1::decode(raw_hash_field)
    }

    // static
    #[inline]
    pub unsafe fn CreateHashFieldValue(hash: u32, type_: Name_HashFieldType) -> u32 {
        BitField_u32_2_30::encode(hash & BitField_u32_2_30::kMax) | BitField_HashFieldType_0_2::encode(type_)
    }

    // static
    #[inline]
    pub unsafe fn CreateInternalizedForwardingIndex(index: u32) -> u32 {
        BitField_u32_4_28::encode(index)
            | BitField_bool_3_1::encode(false)
            | BitField_bool_2_1::encode(true)
            | BitField_HashFieldType_0_2::encode(name_hash_field_type::kForwardingIndex)
    }

    // static
    #[inline]
    pub unsafe fn CreateExternalForwardingIndex(index: u32) -> u32 {
        BitField_u32_4_28::encode(index)
            | BitField_bool_3_1::encode(true)
            | BitField_bool_2_1::encode(false)
            | BitField_HashFieldType_0_2::encode(name_hash_field_type::kForwardingIndex)
    }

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
        let index = BitField_u32_4_28::decode(raw_hash) as i32;
        StringForwardingTable::GetRawHash(
            Isolate::string_forwarding_table(isolate),
            PtrComprCageBase::new_Isolate_ptr(isolate),
            index,
        )
    }

    #[inline]
    pub unsafe fn EnsureRawHash(this: *mut Self) -> u32 {
        Self::EnsureRawHash_optional_bool_ptr(this, std::ptr::null_mut::<optional_bool>())
    }

    #[inline]
    pub unsafe fn EnsureRawHash_optional_bool_ptr(this: *mut Self, out_one_byte_content: *mut optional_bool) -> u32 {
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
            Cast_String__Name(this, SourceLocation::CurrentIfDebug()).op_arrow(),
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
            Cast_String__Name(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            access_guard,
            std::ptr::null_mut::<optional_bool>(),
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

    #[inline]
    pub unsafe fn EnsureHash(this: *mut Self) -> u32 { BitField_u32_2_30::decode(Self::EnsureRawHash(this)) }

    #[inline]
    pub unsafe fn EnsureHash_SharedStringAccessGuardIfNeeded_ref(
        this: *mut Self,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> u32 {
        BitField_u32_2_30::decode(Self::EnsureRawHash_SharedStringAccessGuardIfNeeded_ref(this, access_guard))
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> u32 {
        let field = Self::raw_hash_field_AcquireLoadTag(this, kAcquireLoad);
        if !Self::IsHashFieldComputed(field) {
            return BitField_u32_2_30::decode(Self::GetRawHashFromForwardingTable(this, field));
        }
        BitField_u32_2_30::decode(field)
    }

    #[inline]
    pub unsafe fn TryGetHash(this: *const Self, hash: *mut u32) -> bool {
        let field = Self::raw_hash_field_AcquireLoadTag(this, kAcquireLoad);
        if Self::IsHashFieldComputed(field) {
            *hash = BitField_u32_2_30::decode(field);
            return true;
        }
        if Self::IsForwardingIndex(field) {
            *hash = BitField_u32_2_30::decode(Self::GetRawHashFromForwardingTable(this, field));
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn IsInteresting(this: *mut Self, isolate: *mut Isolate) -> bool {
        // TODO(ishell): consider using ReadOnlyRoots::IsNameForProtector() trick for
        // these strings and interesting symbols.
        if Is_Symbol(&raw const (*this).base.base)
            && Symbol::is_interesting_symbol(Cast_Symbol_Name(this, SourceLocation::CurrentIfDebug()).op_arrow())
        {
            return true;
        }
        let roots = GetReadOnlyRoots();
        let this_tagged = Tagged_Name::new_Name_ptr(this);
        this_tagged.base.base.op_eq_1_usize(roots.toJSON_string().base.base.base)
            || this_tagged.base.base.op_eq_1_usize(roots.get_string().base.base.base)
            || this_tagged.base.base.op_eq_1_usize(roots.then_string().base.base.base)
    }

    #[inline]
    pub unsafe fn IsAnyPrivate(this: *mut Self) -> bool {
        Is_Symbol(&raw const (*this).base.base)
            && Symbol::is_any_private(Cast_Symbol_Name(this, SourceLocation::CurrentIfDebug()).op_arrow())
    }

    #[inline]
    pub unsafe fn IsPrivateInternal(this: *mut Self) -> bool {
        Is_Symbol(&raw const (*this).base.base)
            && Symbol::is_private_internal(Cast_Symbol_Name(this, SourceLocation::CurrentIfDebug()).op_arrow())
    }

    #[inline]
    pub unsafe fn IsAnyPrivateName(this: *mut Self) -> bool {
        Is_Symbol(&raw const (*this).base.base)
            && Symbol::is_any_private_name(Cast_Symbol_Name(this, SourceLocation::CurrentIfDebug()).op_arrow())
    }

    #[inline]
    pub unsafe fn IsPrivateBrand(this: *mut Self) -> bool {
        let is_private_brand: bool = Is_Symbol(&raw const (*this).base.base)
            && Symbol::is_private_brand(Cast_Symbol_Name(this, SourceLocation::CurrentIfDebug()).op_arrow());
        is_private_brand
    }

    // static
    #[inline]
    pub unsafe fn ContainsCachedArrayIndex(raw_hash_field: u32) -> bool {
        (raw_hash_field & Self::kDoesNotContainCachedArrayIndexMask) == 0
    }
}

// The privateness kind of a symbol.
pub type PrivateSymbolKind = u8;
pub mod private_symbol_kind {
    pub const kPublic: u8 = 0;
    pub const kInternal: u8 = 1;
    pub const kFieldName: u8 = 2;
    pub const kBrand: u8 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Name {
    pub base: PrimitiveHeapObject,
    pub raw_hash_field_: atomic_Hash,
}

impl Name {
    #[inline]
    pub unsafe fn raw_hash_field(this: *const Self) -> u32 {
        __atomic_base_Hash_0::load(&raw const (*this).raw_hash_field_.base, memory_order_relaxed).base.to_u32()
    }

    #[inline]
    pub unsafe fn raw_hash_field_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> u32 {
        __atomic_base_Hash_0::load(&raw const (*this).raw_hash_field_.base, memory_order_acquire).base.to_u32()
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

// Mask constant for checking if a name has a computed hash code and the type
// of information stored in the hash field. The least significant bit
// indicates whether the value can be used as a hash (i.e. different values
// imply different strings).
pub type Name_HashFieldType = u32;
pub mod name_hash_field_type {
    pub const kHash: u32 = 2;
    pub const kIntegerIndex: u32 = 0;
    pub const kForwardingIndex: u32 = 1;
    pub const kEmpty: u32 = 3;
}

impl Name {
    // Array index strings this short can keep their index in the hash field.
    pub const kMaxCachedArrayIndexLength: i32 = 7;

    pub const kMaxArrayIndex: u32 = kMaxUInt32 - 1;

    // Maximum number of characters to consider when trying to convert a string
    // value into an array index.
    pub const kMaxArrayIndexSize: i32 = 10;

    // Maximum number of characters in a string that can possibly be an
    // "integer index" in the spec sense, i.e. a canonical representation of a
    // number in the range up to MAX_SAFE_INTEGER. We parse these into a size_t,
    // so the size of that type also factors in as a limit: 10 characters per
    // 32 bits of size_t width.
    pub const kMaxIntegerIndexSize: i32 = 16;

    // For strings which are array indexes the hash value has the string length
    // mixed into the hash, mainly to avoid a hash value of zero which would be
    // the case for the string '0'. 24 bits are used for the array index value.
    pub const kArrayIndexValueBits: i32 = 24;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Name_Hash {
    pub base: BitFieldGroup_Hash_u32,
}

impl Name_Hash {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup_Hash_u32::new(p1) } }
}

impl Name {
    pub const kHashNotComputedMask: i32 = 1;

    // Value of empty hash field indicating that the hash is not computed.
    pub const kEmptyHashField: i32 = 3;

    pub const kDoesNotContainCachedArrayIndexMask: u32 =
        (!(Self::kMaxCachedArrayIndexLength as u32) << BitField_u32_26_6::kShift) | BitField_HashFieldType_0_2::kMask;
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
    pub base: internal_BitFieldGroup_Flags_u32_f38a5,
}

impl Symbol_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_f38a5::new(p1) } }

    #[inline]
    pub unsafe fn private_symbol_kind(self) -> PrivateSymbolKind { self.base.get_BitField_PrivateSymbolKind_0_2() }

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
